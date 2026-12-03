# How message, job and attempt states work

vsms runs three state machines: one for a message, one for a job and one for a webhook attempt. Postgres
holds each one as a transition table, and a trigger refuses any move the table does not list.
`cargo xtask parity` reads the three diagrams on this page and checks that they match those tables.

## The message state machine

Declared as data in `message_state_transitions` and enforced by a `BEFORE UPDATE` trigger (§2.10). The Rust code proposes a transition; Postgres decides whether it's legal.

```mermaid
stateDiagram-v2
    [*] --> accepted

    accepted --> queued: passes routing
    accepted --> rejected: no route / suppressed
    accepted --> cancelled: operator
    accepted --> expired: validity elapsed

    queued --> routed: claimed by dispatch
    queued --> cancelled: operator
    queued --> expired
    queued --> failed: max attempts

    routed --> submitted: provider accepted
    routed --> queued: transient error, backoff
    routed --> failed: permanent error
    routed --> expired
    routed --> cancelled: operator
    routed --> uncertain: indeterminate outcome, do not retry

    submitted --> delivered: DLR success
    submitted --> uncertain: DeliveryUncertain
    submitted --> undelivered: DLR failure, retryable
    submitted --> failed: DLR permanent
    submitted --> expired: no DLR in window

    uncertain --> delivered: late DLR
    uncertain --> failed: late DLR
    uncertain --> expired: 6h timer

    undelivered --> queued: retry
    undelivered --> failed: max attempts
    undelivered --> expired

    delivered --> [*]
    failed --> [*]
    expired --> [*]
    rejected --> [*]
    cancelled --> [*]
```

Terminal states have no outgoing rows in the transition table, so terminality is *data*, not a code branch that someone can forget. An `UPDATE` moving a `delivered` message anywhere raises `SM001` and the transaction aborts.

**Why enforce this in Postgres rather than only in Rust.** Three reasons, in ascending order of how much they'll matter to you:

Every writer is covered, not just the ones that went through your state-machine module. A migration script, a psql session at 2am, an admin CRUD route you forgot to lock down, a future service written by someone who hasn't read this document — all of them hit the same trigger. Business rules that live only in application code are enforced only for the callers that happen to use that code.

It closes the races that optimistic locking alone leaves open. `@version` tells you the row changed under you; it doesn't tell you the *new* state is one you're allowed to move on from. A cancel and a submit racing on the same message can both pass their version check in different transactions; only one can pass the trigger.

And it makes the state machine legible and diffable. `SELECT * FROM message_state_transitions` is the authoritative answer to "can a message go from X to Y", and adding an edge is a migration with a review, not a code change buried in a match arm.

Backoff on retryable failures: 5s, 30s, 2m, 10m, 30m, capped by `maxAttempts` and hard-stopped by `expiresAt`. Default validity 15 minutes for `otp` (a code that arrives after the user gave up is worse than no code), 24 hours for `notification`. This is the schedule `undelivered -> queued: retry` uses (`sms_api::dlr::undelivered_retry_backoff`, #122): `dlr::ingest_one` stamps it onto `Message.leaseUntil` the moment a retryable DLR failure lands a message in `undelivered`, and `backends/crates/sms-worker/src/claim.rs`'s `Claimable for Message::candidates()` — the same shared lease filter every other claim uses — is what actually holds the row back until it elapses. A row whose `expiresAt` runs out first (the "hard-stopped by `expiresAt`" half) is excluded from further retries by that same `candidates()` filter and reaped to `expired` by `expire_stale` instead of retried past its own validity window.

`uncertain` gets its own 6-hour timer, then `expired`. Never retried automatically — a retry on `uncertain` is exactly the double-send you're avoiding. `undelivered` is different in kind, not just in name: it's the state a DLR reports when Orange itself says the failure is retryable, not an ambiguous outcome this system merely suspects might be safe to retry.

Billing note that shapes reconciliation: **Orange bills on submission, not delivery, and does not refund `DeliveryImpossible`.** Your cost ledger increments at `submitted`, not `delivered`, so the delivery-rate dashboard and the spend dashboard measure genuinely different things.

## The job state machine

Same mechanism, simpler graph:

```mermaid
stateDiagram-v2
    [*] --> pending: enqueued
    pending --> running: claimed, lease taken
    pending --> cancelled: operator
    running --> succeeded
    running --> failed: handler error
    running --> pending: lease expired, reclaimed
    failed --> pending: backoff elapsed, attempts < max
    failed --> dead: attempts exhausted
    failed --> cancelled: operator
    dead --> pending: operator requeues (#56)
    succeeded --> [*]
    cancelled --> [*]
```

`running → pending` is the crash path: a worker dies holding a lease, the lease expires, the next claim cycle moves it back to `pending` and increments `attempts`. Because that edge exists in the transition table, reclaiming is a legal move rather than a special case someone has to remember to allow.

**Implementation, #56.** `dead → pending` is the one edge `requeueJob` (`backends/crates/sms-api/src/procedures.rs`, admin Jobs screen) is allowed to propose — an operator's explicit "try this again," resetting `attempts` to 0 and clearing `lastError`/`leaseOwner`/`leaseUntil` so the job gets a fresh run at its full `maxAttempts` budget rather than resuming an already-exhausted counter. Nothing in the automatic pipeline ever writes this edge; `jobs::apply_failure` only ever reaches `dead` from `failed`, never leaves it. `dead` is therefore no longer a true terminal state, the same way #43 made `WebhookAttempt`'s `dead` non-terminal — only `succeeded`/`cancelled` are, for `Job`.

Job kinds, all enqueued by the `scheduler` role with a `dedupeKey`:

| `kind`              | Cadence | Does                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| ------------------- | ------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `expire_stale`      | 1 min   | `submitted`/`uncertain` past validity → `expired`                                                                                                                                                                                                                                                                                                                                                                                                                                             |
| `poll_balance`      | 5 min   | Orange `/contracts`; emit `balance.low`                                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `probe_providers`   | 1 min   | Per-provider health → `Provider.healthy`                                                                                                                                                                                                                                                                                                                                                                                                                                                      |
| `reap_outbox`       | 1 h     | Delete delivered `cratestack_event_outbox` rows >24h; alarm on high-`attempts` rows                                                                                                                                                                                                                                                                                                                                                                                                           |
| `reconcile_clients` | 1 h     | OP client rows with no matching `AppClient` → orphan alert                                                                                                                                                                                                                                                                                                                                                                                                                                    |
| `purge_retention`   | daily   | **#67, done.** Terminal `Message` rows past 90 days: null `body`/`clientRef`/`idempotencyKey`/`stateReason`, overwrite `msisdn` with a placeholder (kept `NOT NULL`), stamp `purgedAt`. `msisdnHash` survives — see §10 — and **no lookup by number matches a purged row** (`lookupDeliveryStatus` excludes `purgedAt` rows and refuses a window older than 90 days, §5.2): the keyed hash is what de-identifies the row. Delete `DeliveryReceipt` rows past their own `receivedAt` + 90 days |
| `cleanup_secrets`   | 1 h     | Deactivate `AppClient` past `retiredAt`. **Not built for the other half of its original job:** the job that would clear an `hmac` endpoint's `prevSecret` after the overlap window; until it exists the overlap ends at the next rotation (§4.4)                                                                                                                                                                                                                                              |
| `anchor_audit`      | daily   | Merkle root of the day's audit rows → append-only store                                                                                                                                                                                                                                                                                                                                                                                                                                       |
| `verify_backup`     | daily   | Restore last night's dump into a scratch database and count rows                                                                                                                                                                                                                                                                                                                                                                                                                              |

The backup-verify job is not optional. An untested backup is a hypothesis.

## The webhook attempt state machine

The worker's `hooks` job (`backends/crates/sms-worker/src/hooks.rs`, #40) moves an attempt through these states:

```mermaid
stateDiagram-v2
    [*] --> pending: enqueued by a subscriber (#38)
    pending --> delivering: claimed
    failed --> delivering: claimed, backoff elapsed
    delivering --> succeeded: 2xx
    delivering --> failed: retryable — backoff scheduled
    delivering --> dead: max attempts exhausted, or 410 Gone
    failed --> pending: replayed by an operator (#43)
    dead --> pending: replayed by an operator (#43)
    succeeded --> [*]
```

`attempt_state_transitions` + `attempts_guard_transition` (§2.10) enforce this the same way `messages`/`jobs` are enforced — the table shipped with #38/#39's `AttemptState` enum, but nothing drove the column until this PR, so no transition table existed to decide against. A crash-abandoned `delivering` lease is reclaimed the same way `Message`'s `routed` state is: a same-state write that renews the lease without incrementing `attempts`, needing no row in the table (same-state writes bypass the guard).

## Related

- [The design spec](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md) holds the sections these come from: 7.4, 7.5 and 8.5. The § numbers above point into it.
- [Changing the schema](changing-the-schema.md) and the [building blocks](architecture/05-building-block-view.md).

# Redirects

`build_http_client` builds an `HttpClients` pair. The `sealed` client follows
none: a `307` would re-send bytes sealed for one audience to another host, and is
an ordinary failed attempt. The `hmac` client keeps reqwest's default policy
(up to ten hops, a `307`/`308` re-sending the signed body), exactly as the
pre-sealed worker did, because other apps' receivers sit behind redirects and the
HMAC scheme is kept unchanged for them. The SSRF-shaped caveat is the old one:
whoever controls an `hmac` receiver's redirects controls where its deliveries
go. Both carry the same 10 s timeout. `hooks_live_postgres.rs` proves each.

# Sealing, per attempt (VS-8)

```mermaid
sequenceDiagram
    participant C as claim_batch
    participant H as hooks::deliver_one
    participant S as Sealer
    participant R as Receiver
    C->>H: attempt (delivering, attempts = n)
    H->>H: fetch the endpoint (audience, url), build the envelope
    H->>S: seal(audience, url, envelope)
    S-->>H: COSE_Sign1 with a fresh cti and iat
    H->>R: POST url, sealed bytes, no redirect followed
    R-->>H: status
    H->>H: write_outcome (succeeded / failed + backoff / dead / 410)
```

A retry runs this whole path again: **every attempt is sealed afresh**, so a
retry after the receiver's 300 s skew still opens and a re-sent nonce is never
what a receiver sees. The endpoint's `audience` is what the seal binds as the
recipient; the route is the path of its `url` (`sms_webhook::delivery_route`).
A delivery that cannot be sealed never reaches the network and is an ordinary
[`Outcome::Retryable`]. The signing key is `WorkerContext::webhook_sealer`, loaded
from `--envelope-signing-key-file`; with none, the worker claims no `sealed`
attempt (above) and `hmac` endpoints are unaffected. The receiver's answer is judged by status alone and
never opened (`sms-webhook`'s `lib.md`, "The answer"). A sealed delivery follows
no redirect.

# `maskRecipient` — enforced upstream, not re-derived here

§4.4/§8.4: an endpoint configured for masked recipients must never see a
plaintext MSISDN. That masking happens once, at insert time, in
`backends/crates/sms-api/src/webhooks.rs::message_payload` — `payload`'s `to`
field is already whatever the matched endpoint's `maskRecipient` called
for by the time this module ever reads the row. This module's own
correctness obligation is narrower but just as real: never reconstruct
or enrich that value from anything else this crate can reach (the
`Message` row, if this crate ever gained a reason to read one here) —
[`build_envelope`] parses `payload` into a `data` object and embeds it
verbatim, touching no field of it individually, so there is no code path
by which a plaintext MSISDN could re-enter the outbound body even by
accident. `hooks_live_postgres.rs`'s `mask_recipient_payload_is_forwarded_
verbatim_never_reconstructed` test proves this against a real HTTP
capture, not just by reading this paragraph.

<!-- markdownlint-disable-file MD041 -- rustdoc sidecar: include_str!'d as module docs, so it opens with prose, not a heading; at the end so the first paragraph stays rustdoc's summary line -->

# What a backlog count costs, and why it stops at 10 001

Both watches use [`crate::claim::count_attempts_waiting`], and a held backlog is exactly
the table that is large (nothing purges attempts, and a subscriber adds one per
event). A `COUNT(*)` over the whole table was the first form, and at about a
million held rows the planner chose a parallel sequential scan of
`webhook_attempts`: some 660 MB read, 0.3 to 3.3 s, on every `hooks` worker every
five minutes. The count is one question per matching endpoint now,
`endpoint_id = $1`, which `webhook_endpoint_due_idx` answers, plus one for the
abandoned leases of those endpoints (`webhook_attempts_lease_reclaim_idx`), each
reading the one indexed column with a `LIMIT` of what is left of the cap, so the
total read is at most 10 001 index entries however deep the backlog. The figure the `warn` carries is exact
up to 10 000 and reads `more than 10000` past it ([`crate::claim::Waiting`]); the exact
number, when an operator wants it, is the query in
`docs/runbooks/deployment.adoc`. `claim.md`, "What a backlog count costs", has
the plans.

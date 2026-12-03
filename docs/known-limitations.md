# Known limitations

These limitations are accepted on purpose. They come from [`OPEN_QUESTIONS.md`](../OPEN_QUESTIONS.md), section 3, and keep its numbers.

## 3. Accepted limitations a reader should not mistake for bugs

Each of these is a deliberate trade with a stated reason. They are open in the
sense that a future requirement could reverse them.

### 3.1 Rotating the hash pepper permanently breaks matching against purged rows

`msisdnHash` survives the 90-day purge and is what post-purge correlation
(opt-out matching, dedupe) runs on. Rotating `SMS_HASH_PEPPER` does **not**
rehash stored rows. A row that still holds a plaintext `msisdn` could in
principle be rehashed by a job that does not exist; a row whose `msisdn` has
already been purged **never can be**.

So after `purge_retention` runs, a pepper rotation silently stops opt-out
matching from working against those rows, and nothing detects the mismatch.
See `backends/crates/sms-api/src/pepper.rs`'s own module doc.

### 3.2 An `Indeterminate` submit trades a possibly-lost message for never sending a duplicate

When a submit times out *after* connecting, the outcome is genuinely unknown,
and the message goes to `uncertain` rather than being retried or failed over.
It leaves the claim candidate set permanently.

**This is a product decision, not a technical one.** For OTP traffic it is
right: a duplicate OTP is worse than one the user re-requests. **If
notification traffic ever wants the opposite, the mapping must differ per
message class** — it currently does not.

### 3.3 Audit anchoring cannot detect deletion of the most recent anchor

The hash chain catches editing or deleting any covered audit row, and any
past anchor that a later anchor references. It cannot catch deletion of the
single newest anchor before anything references it — an anchor stored in the
same database an attacker already controls proves less than the phrase
"tamper-evident" suggests.

Closing this needs real external anchoring (an offsite copy, a notary, or WORM
storage). No such service exists in `deploy/`, and adding one is an
infrastructure dependency rather than a code change.

### 3.4 `occurredAt` on a webhook is the delivery time, not the event time

`WebhookAttempt` carries no creation timestamp, and the framework's own
`ModelEvent::occurred_at` is read and discarded before the row exists. The
`hooks` role stamps delivery time instead — accurate for a first attempt,
wrong by up to the full backoff span (24h) for one that only succeeds on its
last try.

Fixing it needs either a stored event timestamp on `WebhookAttempt` or
threading `occurred_at` through #38's subscriber.

### 3.5 Two `dispatch` workers cannot be detected by the Workers screen

Postgres's own exclusivity guarantee means `pg_locks` can never show two
granted rows for one role. If two workers were genuinely both `dispatch` — the
failure that screen exists to catch, since it means a blocked provider account
— it would be a bug bypassing the lease check entirely, and invisible there.
The screen states this rather than implying otherwise.

### 3.6 Neither a console-account password nor a service-account client key has a rotation/reset path — only provision-a-replacement

`provisionUser` (#52/#58) and `provisionAppClient` (#23) both mint a secret
exactly once — a one-time password, a private key — with no companion
procedure to issue a *new* one against an *existing* row. A user locked out
of their account, or a client that needs its key rotated without downtime,
has no self-service or admin-console recovery today:

- **A user's password** can only ever be set once, at `provisionUser` time.
  There is no write path to `UserCredential` other than that one `create`
  call — `backends/crates/sms-api/src/procedures.rs` has no `resetPassword`-shaped
  procedure, and `UserCredential` itself is `hasRole('system')`-only on
  every action, so nothing short of a new procedure could add one. A locked-
  out account's only recovery is an `owner`/`admin` provisioning a
  *replacement* user under a different email and deactivating the old one —
  the account itself, and its own audit history under that identity, cannot
  be recovered in place.
- **A service-account client's key** has the coarser, but real, fallback
  `AppClient.active`/`retiredAt` already documents (#23, restated in #52's
  own admin screen): retire the old client, provision a new one, migrate the
  integration. That is a real answer, just not a zero-downtime one — there
  is no overlap window (see `@vsms/gateway/app-clients.ts`'s own module
  doc).

Both are the *coarse fallback* this codebase's own convention prefers to
state plainly rather than silently accept: #52/#58's own admin screens do
not hide either gap behind a UI that implies a reset button exists.
Building either a real reset flow needs a decision this file's own opening
paragraph asks for before writing code: how does a caller *prove* they are
the account holder before a new secret is issued to them — email-verified
token, a break-glass CLI command run by someone with database access, or
something else? Nobody has decided.

**Single sign-on (§1.4) narrows this without closing it.** A user provisioned
through Keycloak has no vsms password to lose: recovery is Keycloak's own, and
`deactivate the User` is the revocation. The gap above remains exactly as
described for the local, password-holding accounts — which, by design, are the
break-glass path and so the ones that matter most when everything else is down.

---

# Open questions

Things this system does not yet know the answer to, gathered in one place so
they stop being rediscovered.

**What belongs here:** a question whose answer changes what gets built, and
that reading more of this codebase will not settle. Some need a human
decision, some need evidence nobody has gathered yet, some are accepted
limitations that a future reader should not mistake for oversights.

**What does not:** ordinary unbuilt work. A story that is simply not written
yet lives in GitHub Issues, not here. If the only thing standing between a
question and its answer is someone doing the work, it is not an open
question — it is a ticket.

> **Dated note (2026-10-27, VS-4).** The OpenID Provider is deleted (`docs/architecture.md` §4.3):
> there is no token, no `/login`, no password store (`UserCredential`) and no Keycloak broker. The
> questions below that concern the #211 console-token design, the human login, the password hash
> and the Keycloak single sign-on are superseded, not answered; they are kept as the record of
> what was asked. The console is entered by pairing a browser key (`docs/design/console-pairing.md`).

**Status is a dated snapshot** *(2026-08-13)*. GitHub is the tracker and is
always more current; `docs/roadmap.md` owns sequencing; `docs/architecture.md`
§12 owns what each milestone means. This file owns only the *unknowns*.

---

## 1. Needs a human decision

Nobody can settle these by reading code. Each blocks or reshapes real work.

### 1.1 Does vsms need its own ART title? ([#4](https://github.com/vymalo/vsms/issues/4))

**Blocks:** whether Milestone 7 (SMPP, direct interconnect) exists at all.

Orange's VAS interconnection catalogue requires an ART title — a licence or a
*récépissé de déclaration préalable* — plus a short-code allocation document,
before it will interconnect. ART has enforced this: in 2018 it announced it
would dismantle unlicensed VAS providers' networks, with penalties of
100–500 million FCFA.

**Unverified:** whether a pure API consumer buying capacity from a *licensed
aggregator* needs its own title. The safe reading is that direct MNO
interconnection or a short code unambiguously requires one.

Consequences are binary: no title needed → M7 is cancelled and the system
stays on aggregator HTTP indefinitely; title needed and obtained → M7
proceeds, and inbound STOP handling via a real short code
([#76](https://github.com/vymalo/vsms/issues/76)) becomes possible at all.

**Note this is not blocking anything today, and the 2026-09-17 MTN rewrite did
not change that** — though it is now easy to misread, so state it plainly:
`sms-provider-mtn` targets **MTN direct (MADAPI)**, which is a self-service
customer relationship over ordinary HTTPS, exactly like Orange's developer
API. That is *not* a direct interconnect. "Direct" here means "not through an
aggregator", not "peered with MTN's SMSC". An ART title is about the latter,
so this question becomes urgent only when someone wants real SMPP
interconnect (M7), and nothing in M5 touches it.

### 1.2 Should the console act as the logged-in human? (settled 2026-08-13, [#211](https://github.com/vymalo/vsms/issues/211))

Settled. The record of this question is kept in the maintainers' context repository.

### 1.4 Should humans sign in with a local password or through an external identity provider? (settled 2026-10-19)

Settled. The record of this question is kept in the maintainers' context repository.

### 1.3 Where is this hosted, and does the 90-day decision hold? (settled, recorded for context)

Settled. The record of this question is kept in the maintainers' context repository.

### 1.5 Is sending to AWS an authorised cross-border transfer? (opened 2026-10-21)

**Blocks:** go-live on `aws_sms`, the AWS End User Messaging SMS provider
(`docs/runbooks/aws-sms.adoc`). Does not block Orange or MTN traffic.

§1.3 settled that Law No. 2024/017 requires prior authorisation for *all*
cross-border transfers of personal data, and that "legitimate interest" is not
a lawful basis. That was abstract while every provider was an in-country
operator API. `aws_sms` makes it concrete: `SendTextMessage` hands each
recipient's phone number and the full message body to AWS, in whichever Region
`providers[code=aws_sms].settings.region` names, and AWS has no Cameroon Region (the nearest, `af-south-1`,
is in South Africa). A phone number is personal data, and an OTP or
notification body usually is too.

What vsms does and does not do about it:

- It cannot grant the authorisation or decide the deployment is out of scope.
  Choosing a Region only chooses *which* foreign Region receives the data.
- The 90-day purge (`purge_retention`) clears vsms's own copy of the number
  and body. It does nothing about what AWS retains, and AWS keeps its own
  opt-out list that vsms's `OptOut` table does not see.
- Nothing in the code refuses to send until someone has cleared this. The
  runbook makes it the first prerequisite, and the decision has to be recorded
  somewhere the next operator can find it.

**Needs from a human:** the authorisation (or a documented decision that the
deployment is out of that law's scope, for example because the recipients are
not in Cameroon), obtained before production traffic goes through AWS. Whether
the supervisory Authority is operational and accepting requests is itself
unverified (`docs/architecture.md` §10).

Orange and MTN through their own APIs have a simpler position, which is one
reason to move traffic back to them once their contracts exist; the routing
engine already supports splitting by operator with AWS as the fallback.

---

## 2. Claims nobody has verified against reality

These are not decisions. They are places where the system asserts something
that has never been tested against the real world, and where being wrong is
silent.

### 2.1 The MTN API shape is no longer invented (resolved 2026-09-17)

**Resolved.** `backends/crates/sms-provider-mtn` used to target a placeholder
contract — `POST {base_url}/v1/messages`, Bearer API-key auth, a `201` with a
`messageId` — chosen to match the common pattern across the aggregators §6.2
names as candidates, and transcribed from no vendor's documentation at all.

MTN's real Swagger is now vendored at
`backends/crates/sms-provider-mtn/mtn-sms-v3-swagger.yaml` and the adapter is
rewritten against it (OAuth2 `client_credentials`, `POST
/v3/sms/messages/sms/outbound`, `200` + a `'0000'` `statusCode`, an
eight-value SMPP-derived `deliveryStatus` enum, and an API-registered
`deliveryReportUrl`). See §6.2 for the contract and the maintainer's decision
to target MTN direct rather than an aggregator.

**Every part of the old guess turned out wrong** — auth method, endpoint,
success status code, every request field name, the response shape, every DLR
field name, and the status vocabulary. Worth recording, because the guess was
a *careful* one, built from the common shape across four real aggregators, and
it still matched nothing. The prediction that held up is the one this entry
already made: the `SmsProvider` impl and the connect-vs-read `ProviderError`
classification needed no change, because they follow from what `reqwest`
guarantees rather than from any vendor's behaviour.

The `provider_ref_alt` caveat this entry flagged resolved the opposite way
from the guess, and usefully: MTN's DLR echoes back the caller-supplied
`clientCorrelatorId`, so the alt column is genuinely load-bearing here — the
mirror image of Orange, which reports its own `resource_id` and accepts no
caller token at all.

**What remains unverified** is now the same thing it is for Orange: nothing
has ever been run against a real MTN account. A documented shape is not an
observed one. Note also the provenance caveat in §6.2 — the Swagger was fetched
while `developers.mtn.com`'s TLS certificate was expired.

### 2.2 No message has ever reached a real handset

`docs/runbooks/36-handset-gate.adoc` is the acceptance gate for
[#36](https://github.com/vymalo/vsms/issues/36) and still requires a human
with a real Orange account and a real phone: a message reaching `delivered`
within 15 seconds, and a human-timed `kill -9` against a real (not mocked)
provider.

Everything automated around it — the chaos suite, the fake-Orange fault
injection, the kill-9 reclaim gate — proves the *system's* behaviour under
faults. None of it proves Orange behaves the way this code assumes.

The same is true of `aws_sms` (2026-10-21): its request, error and event
shapes come from AWS's published documentation and botocore's service model,
the SigV4 signer is checked against two independent references, and the SNS
verification is tested against third-party-signed fixtures, but nothing has
been sent through a live AWS account or received from a live SNS topic. The
first real send (`docs/runbooks/aws-sms.adoc`, step 9) is the first real
verification.

### 2.3 A crash between submit and persistence sends the message twice

Known, tested, and accepted rather than fixed. `backends/apps/sms-worker/tests/kill9_reclaim_live.rs`
pins this down as a permanent regression assertion, not a one-off finding: a
`SIGKILL` in the window between an outbound submit and persisting
`providerMessageRef` produces two real submissions on recovery.

`providerMessageRef` has no database-level uniqueness constraint, and nothing
today gives Orange an idempotency key. **Closing this needs a provider-side
dedup key that no adapter currently sends.**

### 2.4 Grey-route detection has no ground truth ([#64](https://github.com/vymalo/vsms/issues/64)) — landed, gap narrowed not closed

Grey routes silently replace the sender ID, which breaks the Article 48
identity requirement and looks fine in every metric except delivery quality.
The issue proposed monthly handset validation per route plus an alert on
delivery-rate divergence between routes that should behave identically —
both landed (`backends/crates/sms-worker/src/jobs/grey_route_watch.rs`,
`RouteValidation`, `docs/runbooks/grey-route-validation.adoc`,
`sms-gateway record-route-validation`).

**What changed: the divergence half is now a real, gated statistical
proxy, and the validation half is now a real, queryable record of staleness
— not a placeholder for either.** "Routes that should behave identically"
is `Message.operator`/`Message.class` grouping, taken from the issue's own
text; a finding requires a 30-message sample floor, a two-proportion z-test
past a conservative threshold, and a 15-point practical-significance floor,
all three, specifically so a small sample never pages anyone. A `Route`
with no `RouteValidation` row in the last 30 days is now visible
(`sms_route_validation_overdue`) rather than invisible.

**What did not change, and cannot change without §2.2's own gate:** neither
half is, or claims to be, a trusted observation of what a handset actually
displays. The divergence check is built entirely from `DeliveryReceipt`-
adjacent outcome counts — a grey route's whole effect is invisible to every
one of them, per this entry's own opening paragraph, so it is evidence
worth investigating, never confirmation. The validation record is exactly
as trustworthy as the human who filed it and exactly as current as its own
`performedAt` — a route that turns grey the day after a passing check
reports "fine" until the next scheduled run or a divergence finding
happens to cross the statistical bar first. **There is still no baseline
to diverge *from* in the sense of "known-good," only "better than its own
peers right now"** — until §2.2's gate runs with real hardware, both halves
remain proxies, documented as such in `grey_route_watch.rs`'s own module
doc and the runbook's closing section.

---

## 3. Accepted limitations a reader should not mistake for bugs

This section is on its own page: [known limitations](docs/known-limitations.md#3-accepted-limitations-a-reader-should-not-mistake-for-bugs).

## 4. Framework questions with a filed answer pending

This section is on its own page: [framework questions](docs/framework-questions.md#4-framework-questions-with-a-filed-answer-pending).

## 5. Questions this session raised and did not settle

Recorded because they came out of doing the work, and would otherwise be lost.

- **Do the six seeded role permission sets match §5.2's intent?** §5.2's table
  is prose ("everything", "all except role editing and owner-level deletes").
  Seeding it required expanding that into explicit lists for the first time —
  a judgement call that deserves a second reader.
- **Should built-in roles live in `0002_bootstrap` or a `seed-roles` command?**
  `Role.builtin` implies they are part of the schema's definition, which is why
  they went into the migration. `seed-dispatch` is precedent for the other
  shape.
- **Should CI verify migrations match the schema?**
  ([#204](https://github.com/vymalo/vsms/issues/204)) Nothing does today. The
  check was performed by hand on every schema-touching PR in this session,
  which is exactly the kind of discipline that stops happening.
- **Is `frontends/packages/sms-client` meant to be committed?** It is generated, partly
  tracked, and not imported at runtime by anything. `frontends/packages/gateway`'s
  hand-rolled seam exists to make swapping to it a one-package change, but
  nobody has decided when that swap happens.

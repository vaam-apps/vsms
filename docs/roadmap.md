# Roadmap

What order the work happens in, what genuinely blocks what, and what has to be true before real traffic.

**This file is about sequencing.** It deliberately does *not* restate two things that live elsewhere and would drift here:

- **Per-milestone acceptance gates** — [`architecture.md` §12](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#12-milestones) is the spec. If this file and §12 disagree about what a milestone *means*, §12 wins.
- **Live status** — GitHub Issues and Milestones are the tracker. `gh issue list --milestone "M3 — Events and webhooks"` is always more current than any prose here.

> **VS-4 (2026-10-27).** The embedded OpenID Provider and the human OAuth plane are deleted
> (`docs/architecture.md` §4.3): `sms-auth`, `/token`, `/jwks.json`, discovery, `/login`, the Keycloak
> broker, the password store, `sms-fake-oidc` and `authkestra` (all since restored behind configuration, below). Everything below that describes M1's
> token issuance, the human login (#194), single sign-on or the demo's "provisioned client" is the
> history of what was built, kept unrewritten; the signed transport (§4.0) replaced all of it.
>
> **Partly restored, behind configuration (owner ruling R5, 2026-10-27).** `auth.methods` and `op:` bring
> the provider back for machine callers (VSA-3a, VSA-3b) and `human_login:` brings `/login`, the password
> store and the `authorization_code` flow back for the console (VSA-4a); the API accepts a person's
> access token since VSA-4b (never as an `owner` or an `admin`), and single sign-on is back under `human_login.sso` (VSA-4c). `docs/architecture.md` §4.10 is the
> reference; this file's sequencing does not change.

The status column below is a **dated snapshot**, not a source of truth. This repo has been bitten four separate times by documentation asserting something the code did not do (see `AGENTS.md`'s corrections on the M1 `/token` claim, `rust-version`, the `/token` rate-limiting table row, and OTP body storage), so treat any status claim older than its date with suspicion and check the tracker.

---

## The shape of it

Milestone numbering is a dependency order, not a schedule, and the work has legitimately run out of order: parts of the admin console (M4) and the backup/restore drill (M6) landed while M3 was still open, because neither was blocked. The phases below group milestones by *what capability they unlock*, which is the more useful question when deciding what to pick up next.

```mermaid
flowchart TB
    subgraph P1["Phase 1 — Foundation"]
        M0["M0 · Schema, encoding, MSISDN"]
        M1["M1 · Auth (private_key_jwt)"]
    end

    subgraph P2["Phase 2 — Deliver a message"]
        M2["M2 · Worker + Orange"]
        M3["M3 · Events + webhooks"]
    end

    subgraph P3["Phase 3 — Operate it"]
        M4["M4 · Admin console"]
        M6["M6 · Retention + operations"]
    end

    subgraph P4["Phase 4 — Survive an operator"]
        M5["M5 · MTN, routing, failover"]
    end

    subgraph P5["Phase 5 — Conditional"]
        M7["M7 · SMPP + direct interconnect"]
    end

    M0 --> M1 --> M2 --> M3
    M2 --> M4
    M3 --> M4
    M2 --> M5
    M4 --> M6
    M5 -.-> M7

    D4["Decision #4 · Own ART title?"]
    D5["Open question 1.5 · Cross-border transfer to AWS"]

    D4 -.gates.-> M7
    D5 -.gates AWS as the provider.-> PROD

    PROD{{"First production traffic"}}
    M3 --> PROD
    M4 --> PROD
    M6 --> PROD
```

---

## Phases

| Phase                       | Milestones | Question it answers                                                                   | Status *(2026-08-13)*                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                         |
| --------------------------- | ---------- | ------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| **1 — Foundation**          | M0, M1     | Can we represent a message, and prove who is asking?                                  | **Done** — 14/14 and 9/9 closed                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| **2 — Deliver a message**   | M2, M3     | Can one SMS reach a real handset, and can the caller find out what happened?          | **Done** — M2 12/12, M3 8/8, both gates passing                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                               |
| **3 — Operate it**          | M4, M6     | Can a human run this without a database console, and does it satisfy Cameroonian law? | M6 **done** (9/9, gate passed). M4 **done** — all twenty stories closed by 2026-08-13 (#53/#55 and #52/#58 last, both on the day #211 unblocked them), and §12's gate passed 2026-08-12 (see item 2 below). One issue remains open on the milestone, #221 — a finding filed rather than folded into the PR that surfaced it, per this file's own convention, not an unbuilt screen                                                                                                                                                                                                                                                                                            |
| **4 — Survive an operator** | M5         | Does traffic keep flowing when Orange breaks?                                         | **Started** (4/6) — `sms-provider-mtn` (#61), the routing rules engine (#62), failover/circuit breakers (#63) and grey-route detection (#64) all landed, leaving the epic (#60) and #65. **#65's automated half landed and the issue stays open on purpose**: §12's M5 gate is not passed until a human runs `docs/runbooks/65-kill-orange-gate.adoc` against a real staging Orange account — the same "automated proof is not the gate" distinction M2's own gate established. #64's two proxies (delivery-rate divergence, handset-validation staleness) are likewise not a substitute for the real-handset evidence `OPEN_QUESTIONS.md` §2.2/§2.4 records as still missing |
| **5 — Conditional**         | M7         | Direct MNO interconnect over SMPP                                                     | Not started, and **may never exist** — see decision #4                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                        |

---

## What actually blocks first production traffic

The list is on its own page: [what blocks first production traffic](roadmap-production-blockers.md#what-actually-blocks-first-production-traffic).

## Multi-country: a new dimension across every phase, decided 2026-09-11

The scope this roadmap was written against was Cameroon alone. It is now Cameroon-first and
extensible, because prospective customers sit in Europe, the USA, Canada, South Asia and elsewhere
in Africa. `docs/design/multi-country.md` is the decision record; this is what it does to sequencing.

**It does not reopen a closed milestone.** M0–M4 and M6 stay done. What changes is that four of
their artefacts carry a Cameroonian assumption in a place that is expensive to move later and cheap
to move now, while no database anywhere holds data: a closed `OperatorCode` enum of four Cameroonian
carriers, three money fields with the currency in the field name, a numbering plan compiled into
`sms-msisdn`, and marketing quiet hours as a UTC+1 constant. Three of those four are schema changes
and one breaks the published SDK wire contract, so this lands as its own staged program rather than
as edits folded into whatever PR touches them next.

**The genuinely new blocker it surfaces is not code.** Serving a European or North American customer
needs an aggregator with coverage there, and vsms has two adapters: one Cameroon-specific, one whose
wire shape is still an unverified placeholder. §6.2's config-driven `AggregatorHttpProvider` was
specified and never built, and it is now on the critical path for every market outside Cameroon.
Sender-ID regimes (10DLC in the USA, TRAI DLT in India) and data-residency conflicts are the other
two, and none of the three is fixed by the five staged schema changes. `aws_sms` is a possible first
answer to the coverage half for destinations AWS reaches (per-market coverage is not verified here); it does
nothing for sender-ID regimes, and it adds a data-residency question of its own rather than answering one.

**What it unblocks immediately.** Stage 1 alone, replacing the hand-rolled Cameroon numbering plan
with libphonenumber metadata, lets any customer's numbers be parsed, validated and masked correctly.
It breaks nothing and every later stage sits behind it. Verified before deciding: libphonenumber
reproduces today's Cameroon behaviour exactly, including the `63x` unallocated blocks and the
8-digit `88x` toll-free range, and it builds static under the musl toolchain the images use.

---

## Where the unknowns live

`OPEN_QUESTIONS.md` at the repo root collects what this system does not know
the answer to — human decisions, unverified claims, accepted limitations, and
filed upstream questions. This file owns *sequencing*; that one owns
*unknowns*. A question whose only obstacle is someone doing the work belongs
in neither: it is a GitHub issue.

## Decisions that gate phases

Belongs to the maintainer, not to engineering. Not answerable by reading more code.

| Decision                                                                        | Blocks                                                                                                                                                                                                                                                   | State |
| ------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----- |
| [#4 — own ART title?](https://github.com/vymalo/vsms/issues/4)                  | **Whether M7 exists at all.** Direct MNO interconnect or a short code unambiguously requires an ART title; whether a pure API consumer buying capacity from a licensed aggregator needs one is unverified. Settle before committing to SMPP, not during. | Open  |
| [`OPEN_QUESTIONS.md` §1.5 — cross-border transfer to AWS](../OPEN_QUESTIONS.md) | **Go-live on `aws_sms`.** Sending numbers and bodies to AWS needs prior authorisation under Law No. 2024/017 (or a decision that the deployment is out of scope). Does not block Orange or MTN traffic.                                                  | Open  |

Three earlier decisions are settled and recorded: [#3](https://github.com/vymalo/vsms/issues/3) (hosting), [#6](https://github.com/vymalo/vsms/issues/6) (`authkestra-op` stays, pinned exactly), and [#5](https://github.com/vymalo/vsms/issues/5) (**2026-08-11**: 90-day minimisation, no split ledger — Law 2010/012 art. 25's ten-year traffic-data requirement is left to infrastructure-level retention outside vsms's own schema, not a parallel table inside it; see `architecture.md` §10 and #67's own PR). `docs/legal/retention-briefing.md` reflected the still-open question and is now stale on this point — the maintainer decided ahead of counsel's answer, not after it.

---

## Already built, ahead of its milestone

Worth knowing so it isn't rebuilt. None of this appears complete in the milestone counts, because it was infrastructure rather than a numbered story:

- **Deployment** — `deploy/` carries a Caddy-edge compose stack, a Helm chart, musl/distroless images for both binaries, an advisory-lock-guarded migrate job (`backends/apps/sms-migrate`), and a GHCR release workflow. Since 2026-09-04 a fresh deployment is one `sms-gateway bootstrap` (console steps optional, per R4) plus `create-app`; the console key is provisioned by a `provision-console-client`/`secrets-fix-perms` one-shot pair with real uid handling, and every image reference carries an owner knob because the repository has moved twice, to `vaam-store` and then to `vaam-apps` (the current default).
- **A third provider, AWS End User Messaging SMS** — `backends/crates/sms-provider-aws-sms` (key `aws_sms`), built so go-live need not wait on the Orange and MTN contracts, with delivery receipts via a signed Amazon SNS callback authenticated by the new `SmsProvider::authenticate_callback` hook. No routing code changed: weights, priority bands and failover already cover splitting traffic between it and the operator routes. Operator procedure: `docs/runbooks/aws-sms.adoc`. Its data-residency prerequisite is a blocker (item 5 above), and it has not run against a live AWS account.
- **Backup and restore** — `deploy/backup-tool` (`vsms-backup backup`/`restore`/`restore-drill`, a Rust rewrite of the original shell scripts) and a real restore drill (#69, the one M6 story already closed).
- **A working demo, with an evaluator** — `just demo` brings up Postgres, a signing key, a provisioned client, a fake Orange, the gateway, the worker (all six roles, `hooks` included) and the console, then runs `examples/node/demo-app`, which sends an OTP over `private_key_jwt`, receives the signed webhooks, verifies them, and exits non-zero unless the message reached `delivered` with at least one verified webhook (2026-09-04). `--profile demo` alone gives the same proof without the console.
- **A GHCR-only showcase** — `compose.demo.yaml` runs the same shape of demo from published images alone (no `cargo build`, no host binaries), with a `console` Compose profile keeping the admin console optional per R4. See that file's own header for how it differs from `compose.yml` and `deploy/docker-compose.yml`.
- **Integration surface** — `sdks/rust/vsms-sdk-rust`, `@vaam-apps/vsms-node` (`sdks/node/vsms-sdk-node`), a generated TypeScript client, and runnable Rust/Node examples including a webhook receiver.
- **CI that actually gates** — the live-Postgres suites run on every PR (they were silently skipped until #118), plus `cargo deny`, R1/R2 rule checks, three-machine state-machine parity, and browserless mermaid parsing. Since 2026-09-04 the same 22-step gate runs locally as `just ci` on a host with only docker, compose and just (`docs/runbooks/testing.adoc`).

---

## Conventions this roadmap assumes

- **A milestone is done when its §12 gate passes**, not when its stories are closed. M2's gate needed a real handset and a human-timed `kill -9`; no amount of green CI substituted for it.
- **Findings get their own issue** rather than being folded into whichever story happened to surface them — that is why #87, #95, #102, #116, #165 and #187 exist.
- **Out-of-order work is fine when nothing blocks it.** The dependency arrows above are real constraints; everything else is preference.

---

## Keeping this current

`AGENTS.md`'s Conventions section makes the check mandatory on **every** PR. The edit usually is not — most PRs change nothing here, and saying so in the PR is a complete answer.

Update this file when a PR **completes a milestone or passes its §12 gate**, **resolves or reframes a blocker or decision**, **changes a dependency** (the graph's arrows are claims about what genuinely blocks what), or **lands infrastructure ahead of its milestone**.

Do **not** update it merely because a story closed — GitHub owns live status and is always more current. When you do touch the status column, move its date to the day you verified it, and verify against `gh` rather than memory. The point of the snapshot being dated is that a reader can tell when to stop trusting it.

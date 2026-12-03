# Roadmap

What order the work happens in, what genuinely blocks what, and what has to be true before real traffic.

**This file is about sequencing.** It deliberately does *not* restate two things that live elsewhere and would drift here:

- **Per-milestone acceptance gates** — [`architecture.md` §12](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#12-milestones) is the spec. If this file and §12 disagree about what a milestone *means*, §12 wins.
- **Live status** — GitHub Issues and Milestones are the tracker. `gh issue list --milestone "M3 — Events and webhooks"` is always more current than any prose here.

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

This is the part milestone numbering hides. **Phase 4 is not a prerequisite.** A single-operator gateway that only reaches Orange subscribers is a smaller product, not an unsafe one — losing MTN traffic is a commercial limitation, and #63's failover is a resilience upgrade over a system that already delivers. Nor does first traffic have to wait for an Orange or MTN contract: `aws_sms` (AWS End User Messaging SMS, `docs/runbooks/aws-sms.adoc`) can carry go-live traffic on its own, at the cost of item 5 below.

Items 1 to 3 of this list are resolved: M3, the diagnostic core of M4 and the compliance items of M6. Their record left this page on 2026-12-03.

What does block it:

4. **No message from this system has ever reached a real handset.** `docs/runbooks/36-handset-gate.adoc` is M2's own acceptance gate and still requires a human with a real Orange account and a real phone: a message reaching `delivered` within 15 seconds, and a human-timed `kill -9` against a real — not mocked — provider. Everything automated around it (the chaos suite, `sms-fake-orange`'s fault injection, the kill-9 reclaim gate) proves how *this system* behaves under faults. None of it proves Orange behaves the way this code assumes. `OPEN_QUESTIONS.md` §2.2.

   This is the item most likely to be mistaken for done, because every milestone gate that *can* be automated has been. It cannot, and nothing in CI will ever turn it green.

   **Status 2026-09-17: blocked on physical presence. It was also blocked on engineering, which nobody knew until Orange's own DLR documentation was read properly.** That earlier "not on engineering" claim was wrong, and is corrected here rather than quietly edited away: `sms-provider-orange-cm`'s DLR parser expected `deliveryInfo` to be an array where Orange sends a single object, so **no real Orange delivery receipt could ever have parsed** — #36's core assertion (a real handset reaching `delivered` within 15s) would have failed with a phone in hand, for a reason the whole live suite was blind to because `sms-fake-orange` emitted the same wrong shape. That, the `202`-instead-of-`200` acknowledgement, and a progress-report mapping that silently destroyed a message's retry path are all fixed (see `AGENTS.md`'s own section on it). The gate is now genuinely physical-presence-blocked, which is what this line previously claimed prematurely. `v0.3.0` shipped with #36 and #65 deliberately open. The maintainer is in Germany; Orange's SMS Cameroon product delivers only to Cameroon numbers, so nothing can be tested toward a German phone, and a German SIM roaming in Cameroon receives via its home operator and proves nothing about MTN or Orange delivery. What can be done remotely is the Orange developer-portal app registration; what cannot is the Orange Money bundle top-up and the handset observation. The runbook is written to be handed to a person in Cameroon with a phone and a terminal — that is the intended way to close it. #65's second, engineering-side precondition is **resolved as of 2026-09-17**: `sms-provider-mtn`'s request/response shape was a documented placeholder, and is now rewritten against MTN's real Swagger (vendored in-crate; see §6.2 and `OPEN_QUESTIONS.md` §2.1). The maintainer's call was to target **MTN direct (MADAPI)** rather than a licensed aggregator, which also sets aside §6.4's sender-ID pre-registration argument for going via one. The adapter is wired into `sms-worker`'s provider registry and `sms-gateway`'s DLR route, so what #65 now needs is a real MTN account and a human in Cameroon with a phone — credentials and physical presence, not engineering. Note MTN DLRs must be switched on (`requestDeliveryReceipt` plus a registered `deliveryReportUrl`), which is an API call and therefore automatable, unlike Orange's manual whitelisting ticket.

5. **Cross-border authorisation, if AWS is the provider.** Sending through `aws_sms` hands every recipient number and message body to AWS in a Region outside Cameroon, and Law No. 2024/017 requires prior authorisation for any cross-border transfer of personal data (`OPEN_QUESTIONS.md` §1.5). Nothing in vsms can grant or substitute for that; the runbook makes clearing it the first prerequisite. This is a blocker only for traffic that goes through AWS. Orange and MTN through their own APIs have a simpler position, which is one reason to move traffic back to them once their contracts exist. The adapter itself is built and tested against fakes and AWS's published formats, but, like item 4, has never run against a live account.
6. **Decision #4 below** — though note it gates M7 only, not first traffic.

---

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

## Conventions this roadmap assumes

- **A milestone is done when its §12 gate passes**, not when its stories are closed. M2's gate needed a real handset and a human-timed `kill -9`; no amount of green CI substituted for it.
- **Findings get their own issue** rather than being folded into whichever story happened to surface them — that is why #87, #95, #102, #116, #165 and #187 exist.
- **Out-of-order work is fine when nothing blocks it.** The dependency arrows above are real constraints; everything else is preference.

---

## Keeping this current

`AGENTS.md`'s Conventions section makes the check mandatory on **every** PR. The edit usually is not — most PRs change nothing here, and saying so in the PR is a complete answer.

Update this file when a PR **completes a milestone or passes its §12 gate**, **resolves or reframes a blocker or decision**, **changes a dependency** (the graph's arrows are claims about what genuinely blocks what), or **lands infrastructure ahead of its milestone**.

Do **not** update it merely because a story closed — GitHub owns live status and is always more current. When you do touch the status column, move its date to the day you verified it, and verify against `gh` rather than memory. The point of the snapshot being dated is that a reader can tell when to stop trusting it.

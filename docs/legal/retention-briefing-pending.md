# Data retention briefing: what waits on the answer

This page is sections 5 and 6 of the [data retention briefing for counsel](retention-briefing.md).

## 5. What is blocked pending the answer, and the cost of delay

**[#67](https://github.com/vymalo/vsms/issues/67)** — implementing the retention purge job — is blocked directly on this decision. Its own issue text states the reason plainly: "the split determines which columns survive, so writing this first means writing it twice." No purge job exists in the codebase today; the `@@retain(days: N)` annotations in the schema (§1b) currently declare intent only and are not enforced by any running process.

**Why late is more expensive than early**, based on facts already documented in the codebase:

- **Rows accumulate from the first production message onward.** There is no live database with real traffic yet, but the moment there is, every day of delay is a day of rows added under the *current*, legally-unvalidated retention shape — rows that may need to be reshaped, re-hashed, or purged retroactively once counsel answers.
- **A purged row cannot be un-purged.** Per `backends/crates/sms-api/src/pepper.rs`'s own documentation, once a row's plaintext `msisdn` is deleted, that row's hash can never be recomputed under a new hashing scheme (e.g., if the pepper rotates, or if counsel requires a different pseudonymisation approach) — there is no plaintext left to rehash from. If the eventual answer requires a different retention shape than what's implemented first, rows already purged under the old shape are stuck; only rows that still have plaintext at the time of the change can be migrated forward. Every day of production traffic under the wrong shape is data that a later correction cannot reach.
- **This makes the ordinary "we can fix it later" software assumption false here.** For most engineering decisions, shipping something imperfect and correcting it later is cheap. For this one, it specifically is not, because purging is a one-way door per row.

---

## 6. Adjacent question worth asking the same counsel together

**[#3](https://github.com/vymalo/vsms/issues/3) — hosting location and cross-border transfer**, tracked separately, is not the subject of this briefing but shares the same statute (Law No. 2024/017) and likely the same counsel. Per the design document's reading, the law requires prior authorisation for *all* cross-border personal-data transfers, and does not recognise "legitimate interest" as a lawful basis for processing. Hosting the gateway and its database outside Cameroon — or routing through an offshore aggregator — would itself be a cross-border transfer under that reading. This bears on retention because the *location* of the long-retained ten-year record (§3) may itself require the cross-border question to be settled first, or the two may need a single combined answer. It is flagged here only to save counsel a second engagement; no analysis of #3 is attempted in this document.

---

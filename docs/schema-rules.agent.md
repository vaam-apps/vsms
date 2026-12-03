# The rules and the CrateStack schema constraints

For agents. The page for people is [CONTRIBUTING.md](../CONTRIBUTING.md). The sections below are copied word for word from the agent guide (`AGENTS.md`) as it stood on 2026-12-03.

## The three rules

Full reasoning in [CONTRIBUTING.md](../CONTRIBUTING.md). In short:

- **R1 — all data access goes through CrateStack delegates. Never raw `sqlx`.** Raw SQL bypasses row-level policy, audit rows, `@@emit` outbox rows and `@version` bumping — all four, silently. Twelve named exceptions (see `CONTRIBUTING.md`'s own table for the full list and reasoning; the four broadest categories are migrations, `pg_advisory_lock`, `LISTEN`/`NOTIFY`, and the `/readyz` probe's bare `SELECT 1`, #157 — it touches no table, so there is no policy to bypass and no audit row to skip, and the delegate alternative would read a real table on an unauthenticated route, which is the DoS amplifier that endpoint must not become). Enforced by `cargo xtask no-raw-sqlx` (`ci/assert-no-raw-sqlx.sh` before the `xtask` PR).
- **R2 — state transitions are proposed by Rust and decided by Postgres.** Legal edges live in `message_state_transitions` / `job_state_transitions`; triggers reject the rest with SQLSTATE `SM001`. Map it to `CratestackError::Conflict` → 409.
- **R3 — nothing that must be written can be `@server_only`.** It excludes a field from create *and* update, so such a field can never be populated.
- **R4 — the admin console is optional; the backend must run without it.** Some deployments ship the backends only, with no admin surface — a supported configuration, not a degraded one. No server-side code may depend on the console existing; every operator action needs a `sms-gateway` subcommand, not only a screen; and both the Helm chart and the compose stack must be able to omit the console without a console-only value becoming a hard requirement. Review test: *if `frontends/apps/admin/` were deleted from this repo entirely, would this change still work?* Currently satisfied by the code layer and **violated by the deployment layer** — see `CONTRIBUTING.md` R4 for the specifics.
- **R5 — Helm charts are built on `bjw-s` common ≥ v4, as one umbrella chart.** Not hand-written manifests, and not a chart per service: `sms-gateway`, `sms-worker`, `admin` and the migrate/seed jobs are one deployable unit sharing a database, a migration ordering and a secret set, so they ship as one release with several controllers. v4 is the floor because the `controllers`/`route` schema this chart is written against is v4's; earlier majors are an incompatible shape, not a bump. Currently pinned at `4.6.2`, via a **classic HTTP repo dependency — no OCI reference for the library chart exists** (verified against the GHCR API and bjw-s-labs' own release workflow, not assumed).
- **R6 — UI architecture: pages compose, smart components decide, dumb components style.** A view file contains **no CSS classes** — not a `className`, not a `cn(...)`, not a hoisted `const COL_ID = "..."`, not a `styles.ts` of class strings. Classes live in dumb components only. Pages compose; smart components (`<name>-screen.tsx`) hold data fetching, permissions, URL state and handlers but no markup or classes; dumb components — the external `@vaam-apps/ui` package (published to npm, changed in its own repo) for anything a second product could use, `frontends/apps/admin/components/**` for app-wide but vsms-specific ones too particular for a public library, `frontends/apps/admin/app/<route>/components/**` for route-local ones — own markup, classes and iteration but know nothing about where the data came from. Also: **avoid `useState`** — URL state belongs in `nuqs`, server data in tRPC/react-query, forms in `react-hook-form`, non-rendering values in `useRef`, and grouped transitions in `useReducer`. Full statement, including the layer table and the reasoning, in the R6 section above.

## Framework constraints that are not in any documentation

Each of these was found by running the toolchain. Each will silently waste an afternoon. Full table with exact error text in [§2.0](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#20-grammar-and-emitter-constraints).

**Will not compile / will not parse:**

- **Scalar list fields panic the server macro** — `String[]` / `Int[]` give `proc macro panicked: unsupported SQLx value type for this slice`. The parser and migration emitter accept them happily; only `include_server_schema!` fails. Multi-values here are space-delimited strings with **sentinel separators** (`" a b "`, so `.contains(" a ")` can't false-match `ab`).
- **Exactly one whitespace character** between field name and type. No column alignment — `id  Cuid` fails with `invalid type reference:`.
- **The parser is line-based.** An `@@allow` cannot wrap onto a second line.
- **Relation scalars and policy comparisons require type-name equality.** A `String` FK to a `Cuid` PK is a hard error, including through `auth().x` comparisons.

**Will compile, and be silently wrong:**

- **`@@use` instead of `@use`** parses, is retained as an unknown attribute, and does not expand the mixin. No error.
- **A misspelled `@@allow` action is dropped**, and deny-by-default makes that operation unreachable.
- **Unknown attributes are ignored** — a typo'd attribute is a no-op.
- **Enum `@default` values are not checked against variants** — a typo reaches the DDL and fails at `psql` time.

**Shape the schema:**

- **Any `@default(...)` excludes the field from `CreateXInput`** — literals included, not just `dbgenerated()`. A `@default` on a caller-settable field makes it unwritable. Kept only where unsettable is the control: `Message.state @default('accepted')` is why no client can create a message that is already `delivered`.
- **Defaulted fields *are* settable on update.** So `@default(auth().x)` protects creation only.
- **`@pii` / `@sensitive` redact audit snapshots only** — they add no serde attribute, so the field is still returned by the API. Not confidentiality controls.
- **Ids must be lowercase alphanumeric, no separator.** `Cuid` is format-guarded `[a-z0-9]{2,32}` on REST query filters, so a `msg_` prefix makes `GET /messages?id=…` return 400. `cs_cuid()` emits 23 chars.
- **No `@@index`, no triggers, no column defaults** come out of the emitter — all hand-written in `0002_bootstrap`. **Foreign keys changed at `=0.7.8`**: the emitter now writes a plain `ON DELETE NO ACTION` `FOREIGN KEY` into `0001_init` for every `@relation`, so the seven hand-written duplicates left `0002_bootstrap`. The trap, found live: **two `FOREIGN KEY` constraints on the same column enforce independently.** Leaving the emitted `NO ACTION` beside a hand-written `CASCADE` does not resolve to the more permissive one — Postgres raises `violates foreign key constraint` on `NO ACTION` before `CASCADE` ever runs, silently reinstating the block. So the three relations that need cascade (`message_parts`, `delivery_receipts`, `webhook_attempts`) **drop the emitted constraint by name** and replace it, rather than adding a second beside it.
- **`pluralize()` is naive** (`ends_with('s') ? +"es" : +"s"`) and there is no `@@map`. `WebhookDelivery` would become `webhook_deliverys` — the model is `WebhookAttempt` for that reason.
- **`upsert` doesn't exist when the `@id` has a default.** Dedupe is `create` + catching SQLSTATE `23505` via `err.db_sqlstate()`.
- **`SKIP LOCKED` is not expressible.** `.for_update()` is. Claim loops use optimistic CAS on `@version`, treating `PreconditionFailed` as "another worker won" — and **`Forbidden` is ambiguous** (policy denied *or* row gone), so log it rather than folding it into the race branch.
- **`@db_enforce` backs `@length`/`@range` with a real `CHECK` and is a silent no-op on `@regex`.** No error, no warning — verified with an isolated probe schema. Anything pattern-shaped needs a hand-written `CHECK (col ~ '...')` in `0002_bootstrap` instead.
- **0.5.0 changed enum-typed columns from native `CREATE TYPE ... AS ENUM` to `TEXT` + `CHECK (col IN (...))`, silently.** Anything referencing the old type name directly — our `message_state`/`job_state` transition-table columns were — breaks at `psql` time on the next full regeneration with `type "message_state" does not exist`. `cratestack check` and `cargo build` both stay green through it; only applying the migration for real catches it.

## Verified toolchain API (don't guess these)

```rust
db.message().find_many()
    .where_expr(FilterExpr::from(message::state().in_([MessageState::accepted]))
                  .and(message::expiresAt().gt(now)))
    .order_by(message::priority().desc())   // appends, doesn't replace
    .limit(n).run(&ctx).await?

db.message().update(id).set(UpdateMessageInput { ..Default::default() })
    .if_match(version).run(&ctx).await?     // required on @version models —
    // but only at RUNTIME, not compile time. `if_match` is a plain
    // `Option<i64>` builder field (`UpdateRecordSet::if_match`,
    // `cratestack-sqlx-0.7.10/src/query/write/update.rs`), defaulting to
    // `None`; omitting the call still compiles and instead returns
    // `Err(CratestackError::PreconditionFailed("If-Match header required for
    // versioned model"))` the first time `run`/`run_in_tx` actually
    // executes. #59 confirmed this live while adding `@version` to ten
    // models: `cargo check --workspace --all-targets` stayed green through
    // every pre-existing call site that had never supplied `if_match` for
    // those models (there were none in production code, but several in
    // live-test fixtures) — the compiler cannot see this gap the same way
    // it cannot see a misspelled `@@allow` action. Never trust `cargo
    // check` to have caught a missing `if_match`; grep for every
    // `.update(` call on a model before/after adding `@version` to it, or
    // run the live suites that actually exercise the write.
```

- Filter helpers: `cratestack_schema::<model_snake>::<fieldNameVerbatimCamelCase>()`.
- Ops: `.eq .ne .lt .lte .gt .gte .in_ .is_null .is_not_null .eq_or_null .contains .starts_with .is_true .is_false`. No `not_in`, `between`, `ilike`.
- `.and()` / `.or()` are on `FilterExpr`, not `Filter` — wrap with `FilterExpr::from(...)`. Separate `where_*` calls are always ANDed.
- Enum variants are lowercase-verbatim: `MessageState::accepted`. `Int` is `i64`. Nullable setters are `Option<Option<T>>`.
- Transactions: every builder has `.run_in_tx(&mut tx, &ctx)`; audit and outbox rows join that transaction. `cratestack::run_in_isolated_tx(pool, isolation, closure)` — the closure takes an owned tx and must return `(T, tx)`.
- `@@emit` is a **real transactional outbox** (row written in-tx, survives process death), but delivery is **synchronous, blocking the mutation, and not panic-isolated**, with no `SKIP LOCKED` on drain and no retry cap. Subscribers must be trivial, idempotent, and must not panic.

## Milestone 0 crates — what was non-obvious

`sms-encoding` and `sms-msisdn` are done ([§3.3](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#33-encoding--write-this-crate-first), [§3.4](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#34-msisdn-normalisation)). Findings that weren't in the design doc's prose and would otherwise get rediscovered the hard way:

- **Segment counting is a packing loop, not division.** A GSM-7 escape pair (`€`, `[`, …) or a UTF-16 surrogate pair (emoji) must not straddle a segment boundary. `ceil(length / per_segment)` undercounts by one on exactly the bodies where the straddle happens — see `backends/crates/sms-encoding/src/segment.rs`.
- **Most uppercase accented vowels are *not* in GSM-7, even though the lowercase forms are.** `à è ù ì ò` are single septets; `À È Ù Ì Ò` are not — only `É` made it into the default alphabet. A body that's one segment in sentence case can become UCS-2 the moment it's upper-cased (e.g. shouty confirmation codes). `Ä Ö Ñ Ü` and their lowercase forms are all encodable either case.
- **Normalisation and transliteration are deliberately different passes, and the split matters for correctness, not just policy.** `normalise` (unconditional) only touches characters that are typographically identical to a GSM-7 character — `’→'`, en/em dash → `-`, NBSP → space. `transliterate_to_gsm7` (opt-in per `App.transliterateToGsm7`) additionally strips accents via NFD decomposition + combining-mark removal, which is *perceptible* (`ç→c`) and must never run by default.
- **Cameroon's numbering plan puts a chunk of mobile numbers in the `2xx` range, not `6xx`.** Camtel mobile is `242`/`243`, sitting inside the fixed-line leading digit `2`. A classifier that assumes "starts with 6 = mobile, starts with 2 = fixed" misclassifies it.
- **`63x` and `643`–`649` are syntactically well-formed 9-digit numbers in no assigned block.** They need a distinct outcome (`Unallocated`) from both "wrong length" and "known-but-not-mobile" — collapsing them into a generic parse failure loses the operator-relevant distinction.
- **The `88x` toll-free/shared-cost range is 6–7 digits after the prefix, i.e. 8 total digits, not 9** — the one legitimate 8-digit number in the plan. It has to be special-cased before the generic "8 digits = pre-2014 legacy number" rejection, or every toll-free number gets misdiagnosed as a legacy number that needs a `6`/`2` prefix guess.
- **`OperatorPrefixTable` ships with zero built-in rows on purpose** ([§3.4](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#34-msisdn-normalisation) is explicit that prefix routing "must never be load-bearing"). The table type does longest-prefix-match lookup only; the actual MTN/Orange/Camtel prefix data belongs in the database, seeded and corrected from observed DLRs, not compiled into the crate.

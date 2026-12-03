# Working on vsms: commands, stack and conventions

For agents. The page for people is [CONTRIBUTING.md](../CONTRIBUTING.md). The sections below are copied word for word from the agent guide (`AGENTS.md`) as it stood on 2026-12-03.

## Layout

`crates/` is libraries, `app/` is binaries, and the dependency arrow only points from `app/` into `crates/`. Internal crates are wired through `[workspace.dependencies]` path entries, so versions and features are set once at the root. Same split as `lightbridge-authz`, for the same reasons. Full tree in [§11](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#11-repository-layout).

## Stack, pinned

|                                                               |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |
| ------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| [CrateStack](https://cratestack.dev/) `=0.17.2`               | Schema-first. `.cstack` generates models, policies, audit, events, REST. Pre-1.0 and moving fast — pin exactly, and **keep the installed CLI on the same version**: a mismatched CLI emits DDL the compiled library never produces. Never below 0.6.0 (see `#87`) and never below 0.5.0 (see the build-cost section).                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                          |
| [Authkestra](https://github.com/marcjazz/authkestra) `=0.8.0` | OIDC provider. 0.3.2 fixed the `GrantType` serde bug that shaped early M1 design (#6). Pin exactly — still moving fast, and the whole family (`-op`/`-engine`/`-resource`/`-axum`) must move in lockstep. The row used to say `authkestra-macros` was transitive and needed `cargo update -p authkestra-macros` to stay in lockstep — checked while bumping to 0.8.0 and found stale for a while already: `authkestra-macros` sits behind a `macros` feature none of the four pins enable (`default-features = false` on all four, root `Cargo.toml`), so it has never actually been in `Cargo.lock` since that flag was set (confirmed absent both before and after this bump). This row itself had already drifted before this bump, the identical shape as the `authkestra-macros` correction two sentences up: it read `=0.5.1` while the real `Cargo.toml` pin had already moved to `=0.5.4` (#329, "chore(deps): bump authkestra family 0.5.1 -> 0.5.4") without this table being touched. See AGENTS.md's authkestra-0.8 section for the 0.5.4 -> 0.8.0 upgrade itself. |
| PostgreSQL 16                                                 | The only coordination mechanism. Queues (`SKIP LOCKED`), leader election (advisory locks), state machines (triggers). No broker, no Redis.                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                     |
| Rust 2021, TypeScript / Next.js 15                            |                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                                |

`sms-api` depends on `cratestack = { package = "cratestack-pg", version = "=0.17.2", features = ["envelope", "cose"] }` — the rename is mandatory, generated code emits absolute `::cratestack::*` paths. `JsonCodec` lives in the separate `cratestack-codec-json` crate. (An earlier revision of this line said `=0.5.0` — stale even before the 0.7.10 bump, and never the actual root `Cargo.toml` pin; corrected while touching this section for that bump, and the version number itself kept current at every bump since.)

## Build cost — fixed upstream, keep the pin

**Do not drop below `cratestack =0.5.0`.** On 0.4.x, `include_server_schema!` expansion was **exponential in relation-graph connectivity**, and this schema could not be compiled at all on a 32 GB machine: rustc was SIGKILLed after 20 min 53 s having driven swap from 20 GB to 45 GB. Measured with synthetic chained schemas, `cargo check`, same machine:

| chained models | 0.4.19             | 0.5.0           |
| -------------- | ------------------ | --------------- |
| 4              | 13.4 s / 1.70 GB   | 8.1 s / 0.48 GB |
| 6              | 568.6 s / 10.49 GB | 1.9 s / 0.40 GB |
| 8              | >600 s, unfinished | 2.5 s / 0.46 GB |
| 16             | —                  | 4.3 s / 0.71 GB |

Cause was a path-local rather than memoised recursion guard in `cratestack-macros/src/relation/recursive_entries.rs`: `visited` was cloned per branch, so every distinct path through the relation graph re-expanded the whole nested module subtree. Reported as [cratestack#252](https://github.com/cratestack/cratestack/issues/252), fixed in 0.5.0. The whole workspace now builds in ~21 s.

Retained because they are cheap and still correct, not because they are load-bearing any more:

- `[profile.dev] debug = "line-tables-only"` — panic backtraces keep file and line, variable/type DWARF is dropped.
- `[profile.release]` is `thin` / `opt-level = 3` / `codegen-units = 16`, with a `[profile.dist]` for shipped artifacts. Fat LTO plus one codegen unit is the worst case for codegen memory — see [cratestack#250](https://github.com/cratestack/cratestack/pull/250). Note a dependency's profile never reaches us; Cargo honours profiles only from the root workspace manifest, so that setting spreads by copy-paste.
- `CARGO_BUILD_JOBS=4` and `CARGO_INCREMENTAL=0` in CI, and `just` recipes cap jobs locally. Raise with `just jobs=8 check`.

## Commands

```bash
# prefer just — the recipes cap CARGO_BUILD_JOBS, bare cargo does not
just check          # cargo check --workspace --all-targets
just test           # unit + in-process only; the live suites stay #[ignore]d here
just lint           # fmt --check, then clippy -D warnings
just all-checks     # fast host-toolchain subset — NOT the whole gate; see `just ci`
just ci             # the ENTIRE CI gate, in one command — needs only docker/compose/just
just routes         # print the generated route table; no database needed
just jobs=8 check   # raise the concurrency cap on a big machine

# the live-Postgres suites (42 test files, 214 #[ignore]d tests as of this
# writing — grep -rc '#\[ignore' backends/ to recount). sms-test-support
# starts (or reuses) its own Postgres via `docker compose -p
# vsms-test-harness -f compose.yml` and applies migrations — no manual
# docker run, no DATABASE_URL. Don't run two of these concurrently: the
# Compose project name is fixed and shared across every invocation.
just test-live
just test-live-clean   # remove the harness container (Compose-project-scoped; never prune)

# the full demo, one command: scratch Postgres, migrations, a signing key, a
# freshly provisioned client, sms-fake-orange, the gateway, the worker, and the
# admin console. Cleanup removes only the container it created, by exact name.
just demo
just demo-status
just demo-down

# apply migrations to a scratch database by hand — still what the psql-side
# CI job does; NOT needed for the Rust live suites any more
createdb vsms_check
DATABASE_URL=postgres://localhost/vsms_check cargo run -p sms-migrate
psql postgres://localhost/vsms_check -v ON_ERROR_STOP=1 -f ci/test-state-machine.sql
dropdb vsms_check

# after editing schema.cstack — but read the CLI-version warning above first:
# an installed CLI newer than the pin emits DDL the pinned library never does,
# and a policy-only @@allow change must not be regenerated at all
cratestack migrate diff --schema schemas/vsms.cstack \
  --out-dir backends/migrations --backend postgres --name <change>
# (the CLI nests its output under <out-dir>/postgres/<timestamp>_<name>/;
#  copy {up,up.pre,down}.sql over 0001_init/ — see "Regenerating migrations")

# after editing schemas/bootstrap.sql
cargo xtask bootstrap-sql backends/migrations/postgres/0002_bootstrap/up.sql

cargo xtask no-raw-sqlx
```

`cratestack migrate diff` has **no `--check` or dry-run mode**; its only flags are `--schema`, `--out-dir`, `--backend`, `--name`, `--allow-destructive`.

**"Parses" is not "compiles."** `cratestack-parser` and `cratestack-migrate` both accept schemas that `include_server_schema!` refuses. Once `crates/` exists, `cargo check -p sms-api` is the real gate. Expanding all 16 models is memory-hungry — budget for it.

## Regenerating migrations — this repo's actual workflow, found the hard way

**Check your `cratestack` CLI version before running any of this — every time, not from memory.** This has drifted before: at the time of #121 (see below) the globally installed CLI was `0.7.4` against a pinned library family of `=0.6.7`, and the newer CLI's emitter produced foreign-key `ALTER TABLE` statements the pinned emitter never had — confirmed by running the diff against the *unmodified* schema and seeing it already disagree with the committed `0001_init`. **Corrected 2026-08-11 (#59): that specific mismatch no longer exists** — `cratestack --version` now reports `0.7.10`, exactly matching the root `Cargo.toml` pin (`=0.7.10`), verified by hand before regenerating anything for that PR. This entry stays as a standing instruction, not a one-time fact, because the two numbers move independently (the CLI is a global install on whatever machine runs this; the pin is a file in this repo) and nothing automated checks them against each other — the next mismatch will look exactly like the last one: a diff that "by the book" silently produces migrations the compiled library never emits. **A policy-only `@@allow` change never touches DDL and must not be regenerated at all** (that is how #121 correctly avoided this). For a real schema change, match the CLI to the pin first, every time.

There is no committed `schema.snapshot.json` baseline, so `cratestack migrate diff` has nothing to diff *against* — every invocation emits the **complete current schema**, not an incremental delta. `0001_init` already followed this shape before anyone here made it a deliberate policy: it contains all 16 (now 19) `CREATE TABLE`s in one file. That's fine and intentional at this stage — there is no live database anywhere, so there is no data-preservation reason to want a true incremental migration.

So: when the schema changes, **regenerate `0001_init` wholesale** with the exact command in §2.10, don't try to hand-write an incremental one. Then regenerate `0002_bootstrap` from `schemas/bootstrap.sql`. Both from scratch, both committed, every time:

```bash
cratestack migrate diff --schema schemas/vsms.cstack --out-dir backends/migrations --backend postgres --name init
# copy the output over backends/migrations/postgres/0001_init/{up,up.pre,down}.sql
# — up.pre.sql only exists when the generator scaffolds one for a blocking
# migration; delete the committed copy if a regeneration stops emitting one
cargo xtask bootstrap-sql backends/migrations/postgres/0002_bootstrap/up.sql
```

The tool also writes `backends/migrations/postgres/schema.snapshot.json` as a side effect. Delete it — this repo doesn't use snapshot-based incremental diffing, and a stale one committed by accident would be misleading.

**Verify against a real database before trusting the regeneration**, not just `cratestack check` — "parses" is not "compiles" is not "applies". `docker run --rm -e POSTGRES_PASSWORD=postgres -p 5432:5432 postgres:16`, apply both migrations in order, then run `ci/test-state-machine.sql`. This is how the 0.5.0 enum-type change below was actually caught — `cratestack check` and `cargo build` both stayed green through it.

## Conventions

- Commits: imperative subject, body explaining *why*. Record framework surprises in the commit body and in §2.0 — that table is the most valuable thing here for whoever comes next.
- **PRs follow [`.github/pull_request_template.md`](../.github/pull_request_template.md), which GitHub prefills.** It is a **convention, not a gate** — say so plainly rather than implying otherwise. There is no `governance-check` job in `.github/workflows/`, and there never has been; a review of #245 found that claim being repeated in agent briefings with nothing in this repository behind it. If enforcement is ever wanted it has to be built; until then a reviewer noticing a missing Verification section is the whole mechanism. The template's own Verification section carries the part that actually matters here — break the guard, show it fail, restore it — for the reason `#87` documents at length.
- Schema changes ship with their migration and a design-doc note if a decision changed.
- New R1 exceptions need reasoning in the PR, not just an allowlist edit.
- **Every PR checks [`docs/roadmap.md`](roadmap.md) and updates it when the PR changes the sequencing picture.** The check is mandatory; the edit usually is not — most PRs change nothing there, and saying so in the PR is a complete answer. Update it when the PR:
  - **completes a milestone or passes its §12 gate** — the phase table's status column, and the snapshot date above it;
  - **resolves, adds or reframes a blocker or decision** — the decisions table, and the "what actually blocks first production traffic" list if the answer moved;
  - **changes a dependency** — something that was blocked no longer is, or a new constraint appears. The mermaid graph's arrows are claims about what genuinely blocks what, not decoration;
  - **lands infrastructure ahead of its milestone** — add it to "Already built, ahead of its milestone", which exists so the next person doesn't rebuild it after reading the milestone counts as complete.

  **Do not update it merely because a story closed.** GitHub owns live status and is always more current; the roadmap deliberately carries only a dated snapshot, and turning it into a changelog would recreate the drift problem it was written to avoid — this file has already recorded four separate incidents of documentation asserting something the code did not do. When you *do* touch the status column for one of the reasons above, move its date to the day you verified it, and verify against `gh`, not memory.

## Docs↔skills parity

The code, its docs and the agent skills in
[vaam-apps/vsms-skills](https://github.com/vaam-apps/vsms-skills) land together
or not at all. The rule, the gate and what a pull request must declare are in
[CONTRIBUTING.md § Docs↔skills parity](../CONTRIBUTING.md#docsskills-parity). The
routing table (which skill a change touches) is vsms-skills'
`skills/vsms-docs-skills/references/skills-parity.md`. vsms-skills' CI runs its
gate against this repository's `main` daily, so a merge that outruns the skills
shows up there as a red build.

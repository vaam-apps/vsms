# One database per test binary

The container above solves inter-process container accumulation, but it
does not by itself solve inter-*binary* row contention: early versions of
this harness pointed every one of the 14 test binaries at the same
`vsms` database inside the one shared container. That database persists
across runs by design (see above), so it accumulates rows from every
suite that has ever run against it. Most suites tolerate this — they
scope their own queries by a freshly generated app/message id — but
`backends/apps/sms-worker/tests/kill9_reclaim_live.rs` cannot: it spawns a *real*
`sms-worker --roles dispatch` process, and that process's claim loop
deliberately selects **any** eligible candidate row, the same way it
would in production. Run after the other 13 suites have left claimable
`accepted`/`queued`/`routed` rows behind, it picks up their leftovers
instead of the one row this test seeded and cares about, and the test's
own message never advances — a real bug, found by running the full
`just test-live` sweep rather than any single suite in isolation.

The fix: every test binary gets its own database inside the one shared
container, derived deterministically from the test binary's own
executable name ([`binary_database_name`] — see its own doc for a
second real collision this design found and fixed live, between two
*different* test binaries that happen to share a file name) so reruns
of the same binary reuse (after dropping and recreating — see below)
rather than endlessly accumulate databases. [`ensure_binary_database`]
drops and recreates it from a shared template database (`vsms_template`)
on every call — "drop and recreate", not just "create if absent", is
what actually stops row accumulation across reruns, not merely the
per-binary split. Applying both migration files via `psql` 14 times
(once per binary) measured slower than applying them once to a template
and using Postgres's own `CREATE DATABASE ... TEMPLATE ...`, which is a
filesystem-level copy — so every binary's own database creation is just
that copy plus a `DROP DATABASE ... WITH (FORCE)` first. `WITH (FORCE)`
(Postgres 13+) terminates any lingering connections to the target
database itself, which matters for exactly this test: a prior run's
`kill -9`'d `sms-worker` subprocess could in principle leave a dangling
connection open to its own scratch database.

The template is re-migrated whenever [`migrations_fingerprint`] of the
working tree's `backends/migrations/postgres/**` no longer matches the
fingerprint stamped onto the template the last time it was built (via
`COMMENT ON DATABASE`, checked against `pg_shdescription`) — not merely
"at most once per container lifetime" the way an earlier version of
this module worked. That earlier version asked only "does
`public.messages` exist in the template?", which stayed true forever
after the template's first-ever migration regardless of what the
migration files looked like on any later run — since the container (and
the template inside it) is deliberately left running between local
`cargo test` invocations, that let a bootstrap-only schema edit run
silently against a stale template until something forced a full
`just test-live-clean`. See [`ensure_binary_database`]'s own doc for the
fingerprint mechanism.

Postgres refuses to `CREATE DATABASE ... TEMPLATE x` while any other
session is connected to `x`, so remigrating the template always shells
out to `psql` (its own separate, self-closing connections) rather than
reusing [`ensure_binary_database`]'s own admin connection to run DDL
against it directly, and the whole ensure-template / drop-and-recreate-
binary-db sequence runs under one held advisory lock (reusing
[`MIGRATION_LOCK_NS`]/[`MIGRATION_LOCK_KEY`]) so two processes can't
interleave a template rebuild with another's `CREATE DATABASE ...
TEMPLATE`. `kill9_reclaim_live.rs` needs no change for this: it already
reads its database URL once from [`database_url`] and passes that exact
string to the `sms-worker` subprocess it spawns via `--database-url`, so
both the test and the process it kills automatically share the same
per-binary scratch database without either needing to know it's
per-binary at all.

# R1

This crate is a named R1 exception in its own right — `CONTRIBUTING.md`'s
own "Live-Postgres test harness" row — and `cargo xtask no-raw-sqlx`
allowlists this file by path. It fits the *spirit* of the "migrations"
exception too: every raw query below exists only to decide whether
`backends/migrations/postgres/**` has already been applied to a throwaway
test database, and to serialize that decision (via
`pg_advisory_lock`/`pg_advisory_unlock` — itself the *second* named
exception) against every other process racing to ask the same question.
No application row is ever read or written here.

# The `rustls` crypto provider gap the binaries' own fix didn't cover

`backends/apps/sms-gateway/src/main.rs` and `backends/apps/sms-worker/src/main.rs` each call
`rustls::crypto::ring::default_provider().install_default()` as the
first line of `main`, documented at length on that call site: dropping
`aws-lc-rs` (`AGENTS.md`'s "rustls, musl, and distroless" section) left
`cratestack-client-rust`'s `reqwest` 0.13.4 dependency — pinned
`default-features = false, features = ["rustls-no-provider"]` — with no
crypto backend baked in, so the *first* TLS handshake it attempts
panics unless something has already installed a provider process-wide.
That fix covers every production binary, because `main` always runs.
**It does not cover test binaries**, whose entry point is the libtest
harness, not either crate's `main` — so any live suite that builds a
`reqwest` 0.13.4 client in-process would panic with "No rustls crypto
provider is configured" the same way an unfixed binary would have.
(Until VS-4 the in-process `GatewayAuth` was the one that did, through
`authkestra_resource`'s JWKS cache; the token verifier is deleted, and the
sealed-request harness in this crate is what builds a client now.)

[`install_default_crypto_provider`] is called unconditionally at the
top of [`database_url`] rather than left for each live suite to
remember: every live suite in this workspace already calls
`database_url` (it is how each one gets a migrated Postgres — see this
module's own doc), so hooking the install there is the one change that
reaches all of them, present and future, with no per-test-file edit and
nothing to re-discover the next time a suite starts building a client.
`sealed::` calls it as well, for a test that builds a sealed client without
ever asking for a database.

# Sealed requests (VS-3)

The API accepts only `COSE_Sign1` envelopes, so a live suite that drives it over
real HTTP cannot send a bearer token. [`sealed`] is the one client for that:
`TestKey::app()` and `TestKey::console()` mint a key, the suite registers its
public half (a `ClientKey` for an app, a paired `ConsoleKey` for a person), and
`SealedClient::request(method, template)` seals, sends and opens the answer.
`Reply::sealed` says whether the answer verified against the pinned server key
or was the layer's unsigned refusal, which is how a test tells a refused
signature from a refused operation. The server keys the suites boot with are
fixed seeds, shared with the gateway-binary suites through key files.

# `config`: the YAML a spawned binary reads (VSC-1)

[`config::TestConfig`] copies the repository's `config/application.yml` next to
a one-off overlay and hands back the `--config`/`--profile` flags, so a suite
that spawns `sms-gateway serve` or `sms-worker` runs on the repository's own
defaults and writes only the providers it needs. The suite names the directory
the copy lives in, `Path::new(env!("CARGO_TARGET_TMPDIR"))`, because cargo sets
that variable when it compiles an integration test and not when the test runs.

<!-- markdownlint-disable-file MD041 -->

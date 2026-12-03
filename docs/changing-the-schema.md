# Changing the schema

This page is a part of [CONTRIBUTING.md](../CONTRIBUTING.md).

## Changing the schema

`schemas/vsms.cstack` is the source of truth for the model layer. `0002_bootstrap` is generated from `schemas/bootstrap.sql`, and `cargo xtask bootstrap-sql-check` fails when the two drift.

```bash
# 1. edit schemas/vsms.cstack

# 2. regenerate the framework migration — --out-dir is the *parent* of the
#    backend directory `migrate diff` writes into (it writes
#    "<out-dir>/postgres/<timestamp>_<name>/{up,up.pre,down}.sql", never
#    "<out-dir>/<timestamp>_<name>/..."; passing backends/migrations/postgres
#    here would double-nest it as .../postgres/postgres/...)
cratestack migrate diff --schema schemas/vsms.cstack \
  --out-dir backends/migrations --backend postgres --name <change_name>
# copy the output over backends/migrations/postgres/0001_init/{up,up.pre,down}.sql
# — up.pre.sql only exists when the generator scaffolds one for a blocking
# migration — then: rm -f backends/migrations/postgres/schema.snapshot.json
# (this repo doesn't commit it — see AGENTS.md's "Regenerating migrations")

# 3. if you touched schemas/bootstrap.sql, regenerate the bootstrap SQL
cargo xtask bootstrap-sql backends/migrations/postgres/0002_bootstrap/up.sql

# 4. prove it applies to an empty database, and that the machines still hold
createdb vsms_check
DATABASE_URL=postgres://localhost/vsms_check cargo run -q -p sms-migrate
psql postgres://localhost/vsms_check -v ON_ERROR_STOP=1 -f ci/test-state-machine.sql
dropdb vsms_check

# 5. once crates exist, prove it still EXPANDS — not just parses
cargo check -p sms-api
```

**Once a deployment has applied `0001_init`, do not regenerate it** — `sms-migrate` records migrations by name and would never run the new file there. Ship the change as a forward migration instead (`0004_import_to_imported` rewrote enum values; `0005_sso_federation` added two models, `0006_client_keys` one more). For new models: copy the generator's `CREATE TABLE`/index/FK statements into the new migration's `up.sql` (and the `DROP`s into `down.sql`), add the hand-written defaults and indexes the emitter cannot write, and add a `(directory, tables)` entry to `ADDED_BY_LATER` in `.xtask/src/migrations_current.rs` — `cargo xtask migrations-current` then strips them from the generator output before comparing with `0001_init` and requires your copy to match the generator verbatim. For a **dropped** model (`0009_drop_openid_provider` dropped five), the migration's `up.sql` is the `DROP TABLE`s, its `down.sql` refuses (a drop is not reversible), and a `(directory, tables)` entry in `DROPPED_BY_LATER` makes the same command remove those tables' statements from `0001_init` before comparing; it fails if the migration does not drop every one of them.

Step 5 is not redundant with step 4, and the distinction has bitten this project already. `cratestack-parser` and `cratestack-migrate` will both happily accept a schema that `include_server_schema!` refuses to compile. A schema can be valid to two of the three tools and still not build.

## Schema constraints that are not obvious

Every one of these was found by running the toolchain, not by reading its documentation. [§2.0](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#20-grammar-and-emitter-constraints) has the full table with the exact error each produces.

- **Exactly one whitespace character** between a field name and its type. No column alignment — `id  Cuid` fails with `invalid type reference:`.
- **The parser is line-based.** An `@@allow` cannot wrap onto a second line.
- **`@use(Mixin)` is single-`@`.** `@@use` parses, is silently retained as an unknown attribute, and does not expand the mixin. There is no error.
- **A misspelled `@@allow` action is silently dropped**, and deny-by-default then makes that operation unreachable.
- **No model may declare a list field.** `String[]` and `Int[]` panic `include_server_schema!`. Multi-values are space-delimited strings with sentinel separators — `" a b "` not `"a b"`, so `.contains(" a ")` cannot false-match `ab`. `sms-core` owns `pack()` / `unpack()`.
- **Any `@default(...)` excludes the field from the create input**, literals included.
- **Ids must be lowercase alphanumeric, no separator.** `Cuid` is format-guarded as `[a-z0-9]{2,32}` on REST query filters, so a `msg_` prefix makes `GET /messages?id=…` return 400. `cs_cuid()` emits 23 chars.
- **No `@@index`, no foreign keys, no triggers** come out of the emitter. All hand-written in `0002_bootstrap`.
- **`pluralize()` is naive** (`ends_with('s') ? +"es" : +"s"`) and there is no `@@map`. Model names here were chosen to pluralise cleanly — `WebhookDelivery` would have become `webhook_deliverys`, which is why the model is `WebhookAttempt`.

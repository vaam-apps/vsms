# The design spec

This page held the design spec of vsms until 2026-12-03. The spec ran to 52,648 words, in sections 0
to 13. By the owner's decision of 2026-12-03, this repository keeps only short pages, so the spec now
lives in the maintainers' private context repository.

The last public version is still readable:
[`docs/architecture.md` at commit `aecdc9f`](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md).
Code comments, runbooks and tests cite it as `docs/architecture.md §N.N`. Those section numbers point
into that version.

## Where its parts are now

| Part of the spec | Where it is now |
| --- | --- |
| The architecture: goals, context, building blocks, decisions and glossary | [arc42](architecture/README.md) |
| The message, job and webhook attempt state machines (7.4, 7.5 and 8.5). `cargo xtask parity` reads them | [State machines](state-machines.md) |
| The hand-written SQL of 2.10. `cargo xtask bootstrap-sql` generates `0002_bootstrap` from it | `schemas/bootstrap.sql` |
| How to change the schema, and the rules it follows | [Changing the schema](changing-the-schema.md) |
| What blocks production, and what comes next | [Roadmap](roadmap.md) |

## How the bootstrap SQL is generated

`cargo xtask bootstrap-sql backends/migrations/postgres/0002_bootstrap/up.sql` builds the migration
from `schemas/bootstrap.sql`. The `migrations` job runs `cargo xtask bootstrap-sql-check`, which fails
when the committed migration differs from what the file generates.

The migration's header still says it is generated from this page. That line stays, because changing
it would change a migration that databases have already applied.

# vsms — agent guide

A2P SMS gateway, **Cameroon-first and extensible to any country**. OTP and notification delivery, provider abstraction over HTTP APIs and SMPP, Next.js admin console.

## Read first

- [`docs/design/multi-country.md`](docs/design/multi-country.md) before you touch numbers, money, operators or quiet hours. Cameroon is the default case, not the only one.
- [`docs/architecture.md`](docs/architecture.md) before a design decision. It says where each part of the spec is now.

## Commands

Prefer `just`: its recipes cap `CARGO_BUILD_JOBS`.

- `just check`, `just test`, `just lint`: the fast loop.
- `just ci`: the whole CI gate. It needs only Docker, Compose and `just`.
- `just test-live`: the live-Postgres suites. Never run two at once.
- `just demo`: the full stack on one machine.
- After you edit `schemas/bootstrap.sql`: `cargo xtask bootstrap-sql backends/migrations/postgres/0002_bootstrap/up.sql`.

More: [`docs/development.agent.md`](docs/development.agent.md).

## Rules

The reasons are in [`CONTRIBUTING.md`](CONTRIBUTING.md) and [`docs/schema-rules.agent.md`](docs/schema-rules.agent.md).

- **R1**: all data access goes through CrateStack delegates. Never raw `sqlx`, except the named exceptions.
- **R2**: Rust proposes a state transition; Postgres decides it. An illegal edge is SQLSTATE `SM001`, mapped to 409.
- **R3**: nothing that must be written can be `@server_only`.
- **R4**: the admin console is optional. The backend runs without it.
- **R5**: the Helm chart is one umbrella chart on `bjw-s` common v4 or later.
- **R6**: pages compose, smart components decide, dumb components style. The layer table is in [`docs/ui-architecture.agent.md`](docs/ui-architecture.agent.md); `cargo xtask r6` checks it.
- `backends/migrations/postgres/0001_init/` is generated. Never edit it by hand.
- No bash or Python scripts (the containerize-tooling direction): a check is `cargo xtask <check>`, and application processes run in pinned containers through Compose.
- Do not delete a guard in [`docs/invariants.agent.md`](docs/invariants.agent.md) without reading why it exists.
- The code, its docs and the skills in `vaam-apps/vsms-skills` land together ([`CONTRIBUTING.md`](CONTRIBUTING.md#docsskills-parity)).
- Every pull request checks [`docs/roadmap.md`](docs/roadmap.md) and updates it when the sequencing changes.

## Where things are

- Docs index: [`docs/index.md`](docs/index.md). Architecture (arc42): [`docs/architecture/`](docs/architecture/README.md).
- Open questions: [`OPEN_QUESTIONS.md`](OPEN_QUESTIONS.md).
- The project log this guide used to hold is kept in the maintainers' context repository.

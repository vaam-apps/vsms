# vsms

An A2P SMS gateway for Cameroon — OTP and notification delivery over MTN and Orange, with a provider abstraction that covers both HTTP APIs and SMPP.

**Status *(snapshot, 2026-08-13 — [`docs/roadmap.md`](docs/roadmap.md) is the maintained version, and GitHub Issues is the real tracker)*:** foundations and delivery are done. Schema, migrations, encoding, and MSISDN parsing; a signed transport (every request a COSE_Sign1 message under a registered key, no tokens) and console pairing in place of a login; a real worker — leader election, optimistic-CAS claim loops, the message and job state machines, DLR ingestion, a job queue; and signed, at-least-once webhooks with retries and circuit breaking. Retention, audit anchoring, backup with a real restore drill, and alerting are done. The admin console is partly built (messages, dashboard, jobs, workers, providers, routes); MTN, the routing rules engine, and failover have landed.

**One thing gates real traffic, and it is not code: [#36](https://github.com/vymalo/vsms/issues/36) — no message from this system has ever reached a real handset.** That needs a human with a real Orange account and a real phone. Everything automated around it proves how *this* system behaves under faults; none of it proves Orange behaves the way this code assumes.

You can run all of it locally, with no carrier account, in one command — see [local development](docs/runbooks/local-development.adoc).

## Getting started

Which door you want depends on what you're doing:

| You want to…                                        | Start here                                                                                                                                    |
| --------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------- |
| **Send SMS through vsms** from your own application | [`docs/integrating.md`](docs/integrating.md) — credentials and signing, sending, message states, webhooks                                     |
| **Run the whole thing locally**, no carrier account | [`docs/runbooks/local-development.adoc`](docs/runbooks/local-development.adoc) — `just demo` and what it gives you                            |
| **Work on vsms itself**                             | [`docs/runbooks/getting-started.adoc`](docs/runbooks/getting-started.adoc), then [`CONTRIBUTING.md`](CONTRIBUTING.md)                         |
| **Run the entire CI gate before opening a PR**      | [`docs/runbooks/testing.adoc`](docs/runbooks/testing.adoc) — `just ci`, one command, only `docker`/`docker compose`/`just` needed on the host |
| **Deploy or operate it**                            | [`docs/runbooks/deployment.adoc`](docs/runbooks/deployment.adoc) and [`docs/runbooks/`](docs/runbooks/README.adoc)                            |

The short version, for a developer who just wants it running:

```bash
git clone https://github.com/vaam-apps/vsms.git
cd vsms
just demo
```

That brings up a scratch Postgres, the gateway, the worker, a fake Orange, and the admin console, wired together with a provisioned client — and a message reaches `delivered` without a single real SMS being sent. `docker compose -f compose.dev.yaml --profile console logs demo-app` shows the whole round trip proved for you, end to end, including a real signed webhook that verifies (`examples/node/demo-app`).

## How it works

- [Architecture (arc42)](docs/architecture/README.md): goals, context, building blocks, decisions, glossary.
- [A tour of the repository](docs/repository-tour.md): the folders, the stack and the design notes.
- [Integrating with vsms](docs/integrating.md): send a message and read its state.
- [Receiving webhooks](docs/receiving-webhooks.md): the events, and the sealed and HMAC delivery modes.
- [Known limitations](docs/known-limitations.md): what is accepted on purpose.
- [Roadmap](docs/roadmap.md) and [open questions](OPEN_QUESTIONS.md).

## Contributing

Read [CONTRIBUTING.md](CONTRIBUTING.md).

## Licence

MIT — see [LICENSE](LICENSE).

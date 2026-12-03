# 1. Introduction and goals

vsms is a self-hosted A2P SMS gateway. It sends OTP and notification messages for one
organisation's own applications. It is Cameroon-first: it reaches MTN and Orange directly, and
AWS End User Messaging SMS as an additional route. Other countries are reached through data
and configuration, not code changes. Operators manage it through a Next.js admin console.
Source: [`docs/architecture.md`](../architecture.md), the scope line.

## Quality goals

| Priority | Goal                    | What it means                                                                                                                                       | Source                                      |
| -------- | ----------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------- |
| 1        | No shared secrets       | Every request is a COSE_Sign1 envelope signed with a key the caller made. vsms stores only public keys. There are no API keys, tokens or passwords. | Spec §4.0, §4.2                             |
| 2        | Correct message state   | Rust proposes a state transition and Postgres decides it. Transition tables and triggers reject an illegal edge.                                    | Spec rule R2, §7.4                          |
| 3        | Survive an operator     | Traffic keeps flowing when one carrier breaks: routing rules, failover and a circuit breaker per provider.                                          | Spec §6.3, [roadmap](../roadmap.md) phase 4 |
| 4        | Few moving parts        | PostgreSQL is the only coordination mechanism: no broker, no Redis, no consensus library.                                                           | Spec §1                                     |
| 5        | The console is optional | The backend runs without the admin console. Every operator action needs a `sms-gateway` subcommand.                                                 | Spec rule R4                                |

## Stakeholders

| Who                    | What they need                                                                                          |
| ---------------------- | ------------------------------------------------------------------------------------------------------- |
| Application developers | Send OTPs and notifications, and receive delivery events by webhook ([Integrating](../integrating.md)). |
| Operators              | Manage apps, providers, routes and sender IDs in the console or the CLI.                                |
| Deployers              | Run the stack with Helm or Compose ([runbooks](../runbooks/README.adoc)).                               |

# 5. Building block view

Three tiers and one database. Source: spec §1 (system topology), §7 (the worker node) and the
`description` of each crate's `Cargo.toml`.

```mermaid
flowchart TB
    subgraph online["Online tier: stateless"]
        GW["sms-gateway<br/>API server (sms-api)"]
        ADMIN["admin<br/>Next.js console"]
    end
    WORKER["sms-worker<br/>background roles"]
    MIGRATE["sms-migrate<br/>one-shot migrations"]
    PG[("PostgreSQL 16<br/>system of record")]

    ADMIN -- "carries sealed bytes" --> GW
    GW -- "row + outbox row, one transaction" --> PG
    PG <-- "claim loops, advisory locks" --> WORKER
    MIGRATE -- "applies migrations" --> PG
```

## Containers

| Container     | Code                                                           | What it does                                                                                                                                        |
| ------------- | -------------------------------------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------- |
| `sms-gateway` | [`backends/apps/sms-gateway`](../../backends/apps/sms-gateway) | The API server. It serves the CrateStack router, the procedures and the event subscribers of `sms-api`. Stateless: run N of it.                     |
| `sms-worker`  | [`backends/apps/sms-worker`](../../backends/apps/sms-worker)   | All background work, in one binary. Roles are chosen at start-up; singleton roles elect themselves with a Postgres advisory lock (spec §7.1, §7.2). |
| `admin`       | [`frontends/apps/admin`](../../frontends/apps/admin)           | The optional operator console (rule R4).                                                                                                            |
| `sms-migrate` | [`backends/apps/sms-migrate`](../../backends/apps/sms-migrate) | Applies the committed migrations once, under an advisory lock.                                                                                      |
| PostgreSQL    | —                                                              | The system of record, the queues and the state machines.                                                                                            |

## Libraries

| Crate                                                                | Role                                                                                                 |
| -------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------- |
| `sms-api`                                                            | The generated CrateStack surface: models, policies, REST router, procedures.                         |
| `sms-config`                                                         | The YAML deployment configuration of `sms-gateway` and `sms-worker`.                                 |
| `sms-core`                                                           | Conventions shared across the gateway.                                                               |
| `sms-encoding`                                                       | GSM-7 or UCS-2 analysis, normalisation and transliteration of SMS bodies.                            |
| `sms-msisdn`                                                         | E.164 normalisation and line-type classification, every country, Cameroon by default.                |
| `sms-routing`                                                        | The pure route-selection engine (spec §6.3).                                                         |
| `sms-provider`                                                       | The `SmsProvider` trait every adapter implements.                                                    |
| `sms-provider-http`                                                  | The shared HTTP transport classification of the HTTP adapters.                                       |
| `sms-provider-orange-cm`, `sms-provider-mtn`, `sms-provider-aws-sms` | One adapter per carrier.                                                                             |
| `sms-webhook`                                                        | Outbound webhook delivery, sealed or HMAC.                                                           |
| `sms-worker`                                                         | The worker as a library: roles, leases and claim loops.                                              |
| `sms-metrics`                                                        | The Prometheus metrics of the gateway and the worker.                                                |
| `sms-auth`                                                           | Stores over the CrateStack delegates for the sign-in paths a deployment turns on (spec §4.9, §4.10). |

Test and demo crates: `sms-fake-orange`, `sms-fake-aws`, `sms-fake-oidc`, `sms-test-support`, and
the `vsms-demo-seed` app. None of them is a production binary.

The SDKs are in [`sdks/`](../../sdks): `vsms-sdk-rust`, `vsms-sdk-wasm` and the Node SDK
([SDKs](../sdks.md)).

# 9. Architecture decisions

vsms records its decisions in three places.

| Decision                                                                                                                                                        | Where it is                                                                                       |
| --------------------------------------------------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------- |
| The decisions locked in the current revision: tenancy, operator path, admin UI, transport, machine auth, identifiers, eventing, background work, state machines | [Spec, "Decisions locked in this revision"](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#decisions-locked-in-this-revision) |
| The engineering rules R1 to R3                                                                                                                                  | [Spec, section R](https://github.com/vaam-apps/vsms/blob/aecdc9f/docs/architecture.md#r-engineering-rules)                                         |
| The rules R1 to R6, with their reasons                                                                                                                          | [CONTRIBUTING.md](../../CONTRIBUTING.md)                                                          |
| The multi-country decisions 1 to 7                                                                                                                              | [Multi-country](../design/multi-country.md)                                                       |
| The console redesign's decision ledger                                                                                                                          | [Console redesign: decisions](../design/console-redesign-decisions.md)                            |

## ADRs

| Title                      | Status                      | Date       |
| -------------------------- | --------------------------- | ---------- |
| GDPR engineering readiness | Accepted for implementation | 2026-09-13 |

The ADR and its implementation RFC are kept in the maintainers' private context repository.

# 3. Context and scope

vsms sits between your applications and the SMS carriers. Source: spec §1 (system topology),
§4.0 (the signed transport) and §6.2 (adapters).

```mermaid
flowchart LR
    APP["Your apps"]
    HUMAN["Operators<br/>(browser)"]
    PHONE["vaam admin phone"]
    VSMS["vsms"]
    CARRIERS["Carriers<br/>Orange CM · MTN · AWS End User Messaging SMS"]

    APP -- "sealed request (COSE_Sign1)" --> VSMS
    HUMAN -- "sealed request, paired browser key" --> VSMS
    PHONE -- "pairs a console key" --> VSMS
    VSMS -- "submit" --> CARRIERS
    CARRIERS -. "delivery receipt (DLR)" .-> VSMS
    VSMS -- "webhooks, sealed or HMAC" --> APP
```

## What crosses each boundary

| Neighbour                  | In                                            | Out                                                               | Source                                                     |
| -------------------------- | --------------------------------------------- | ----------------------------------------------------------------- | ---------------------------------------------------------- |
| Your apps                  | Requests signed with the app's Ed25519 key    | Signed responses; webhooks, sealed or HMAC per endpoint           | Spec §4.0, §4.2, §4.4                                      |
| Operators                  | Requests signed with a key their browser made | The admin console                                                 | Spec §4.3, [console pairing](../design/console-pairing.md) |
| vaam admin phone           | The pairing of a browser key to a person      | —                                                                 | [Console pairing](../design/console-pairing.md)            |
| Orange CM                  | Delivery receipts                             | Messages, over Orange's HTTP API with OAuth2 `client_credentials` | Spec §6.2                                                  |
| MTN                        | Delivery receipts                             | Messages                                                          | Spec §6.2                                                  |
| AWS End User Messaging SMS | Receipts through SNS                          | Messages                                                          | Spec §6.2                                                  |

Out of scope: tenancy across organisations. vsms serves one organisation with several apps
(spec, "Decisions locked in this revision").

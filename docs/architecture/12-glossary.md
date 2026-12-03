# 12. Glossary

| Term           | Meaning                                                                                                                           | Source                                                     |
| -------------- | --------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------- |
| A2P            | Application-to-person SMS: messages an application sends to people, such as OTPs and notifications.                               | Spec, scope line                                           |
| DLR            | Delivery receipt: the carrier's report of what happened to a message. It arrives as a callback.                                   | Spec §1, §6.2                                              |
| MSISDN         | A phone number. vsms normalises it to E.164.                                                                                      | `sms-msisdn`                                               |
| GSM-7, UCS-2   | The two SMS encodings. A body that GSM-7 cannot encode is sent as UCS-2, with fewer characters per segment.                       | Spec §3.3, `sms-encoding`                                  |
| Segment        | One SMS of a longer message.                                                                                                      | Spec §3.3                                                  |
| Sealed request | A request sent as a COSE_Sign1 envelope, signed with a key the caller made.                                                       | Spec §4.0                                                  |
| `ClientKey`    | The registered Ed25519 public key of an app's client.                                                                             | Spec §4.2                                                  |
| `ConsoleKey`   | The registered public key of a person's paired browser.                                                                           | Spec §4.3, [console pairing](../design/console-pairing.md) |
| Sender ID      | The name a message shows as its sender. Registration is per channel; every channel checked caps it at 11 characters.              | Spec §2.3                                                  |
| Route          | A rule that picks a provider for a message.                                                                                       | Spec §6.3                                                  |
| Grey route     | A route through SIM farms or international grey routing rather than a legitimate interconnect. Carriers block it without warning. | Spec §6.4                                                  |
| Provider       | A carrier or aggregator that vsms submits messages to, through an `SmsProvider` adapter.                                          | Spec §6.1                                                  |
| Role           | A kind of background work `sms-worker` runs, such as `dispatch` or `hooks`.                                                       | Spec §7.1                                                  |
| `SM001`        | The SQLSTATE a Postgres trigger raises on an illegal state transition. vsms maps it to HTTP 409.                                  | Rule R2                                                    |

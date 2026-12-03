# Webhook delivery modes: sealed and HMAC

This page is a part of [receiving webhooks](receiving-webhooks.md). It says how to check each delivery mode.

### Sealed mode

Choose an audience **only you can have**: your own origin (`https://hooks.example.com`) is the natural one. The gateway gives each name to one endpoint, so a generic name may be taken, and the operator creating your endpoint cannot be asked to guess. It cannot be `vsms`.

**A sealed delivery is a sealed request, not a signed one.** The body is a `COSE_Sign1` message signed with the gateway's own key — the one that signs its answers — so there is no webhook secret to store, no signature header to check and nothing to rotate. You pin the two public keys you already pin for the SDK (`sms-gateway server-keys`) and open the body. **One key signs every app's deliveries**, so the signature and the audience tell you only that vsms sent this to your name; the envelope also carries the `endpointId` and `appId` it was made for, inside the signed body, and you compare them with your own (obligation 1). The `endpointId` is the binding: a receiver serves exactly one endpoint.

The envelope of a sealed delivery (inside the sealed body):

```json
{
  "id": "c8f2a1b3d4e5f60718293a4b5",
  "eventId": "7d1c3f0e-2b9a-4c5e-9a61-0f3b8e2d4a17",
  "type": "message.delivered",
  "occurredAt": "2026-07-28T14:03:11Z",
  "appId": "c9c1eb3d4e5f60718293a4b5c",
  "endpointId": "cd7e0f1a2b3c4d5e6f7a8b9c0",
  "data": {
    "messageId": "c4f2a1b3d4e5f60718293a4b5",
    "appId": "c9c1eb3d4e5f60718293a4b5c",
    "clientRef": "otp-login-4471",
    "to": "+2376xxxxx89",
    "state": "delivered",
    "operator": "orange",
    "segments": 1,
    "deliveredAt": "2026-07-28T14:03:09Z",
    "costXaf": "22.00"
  }
}
```

`id` is the dedupe key. `eventId` is the id of the event that produced it. `endpointId` is your endpoint's id and `appId` your `App`'s: both are shown on the endpoint's screen in the console, and the endpoint id is also in the answer when the endpoint is created. A sealed delivery sends none of the `X-Sms-*` headers of the HMAC scheme: a header is no part of a seal, so nothing outside the sealed body is meant to be believed.

Three obligations on a correct receiver:

1. **Open the body.** With the Node SDK, `new WebhookOpener({ serverKeys, audience, route, appId, endpointId }).open(rawBody)` (`rawBody` is the request's bytes, a `Buffer`; not text a framework decoded); with the Rust SDK, `WebhookOpener::new(&server_keys, audience, route, app_id, endpoint_id)?.open(&body).await`. `audience` is the name on your endpoint, `route` is the **whole path** of its URL (one literal route, such as `/webhooks/vsms`, with no query; nothing in front of you may rewrite it: an ingress that strips a prefix makes every delivery a `401`), `app_id` is your `App`'s id and `endpoint_id` your endpoint's. There is no opener without both. **`endpointId` is the binding**: a receiver serves exactly one endpoint, whose id it learns when the endpoint is created, and it is the one signed value nobody but the gateway chooses; whoever may create endpoints can register one under your `app_id` and, whenever your audience name is free, give it that name too. `appId` additionally catches an endpoint registered under another app, and the unique audience is defence in depth, not the binding. Anything that does not open — a forgery, a body sealed by a key you did not pin, a delivery made for another app or endpoint, a replayed body, a timestamp more than 300 seconds off — is **one** answer: reply `401`. A body addressed to a different audience or route does not verify at all, for the same answer. Behind several replicas, give the Rust opener a nonce store they share (the default is per process; the Node opener's cannot be replaced), or lean on obligation 2.
2. **Dedupe on `id`.** Delivery is at-least-once. A retry, and an operator's replay, arrive as a *new* sealed request (new nonce, new timestamp) with the same `id`; the nonce stops a captured request being replayed, it is not your dedupe key. You will eventually see a duplicate.
3. **Ack fast, process after.** Return 2xx immediately; slow handlers trip the endpoint's circuit breaker and get retried. vsms judges a delivery by the status alone and never opens your answer.

If you run your own cratestack `EnvelopeLayer` instead of an SDK, declare the route as `POST <path>` with the contract digest `c61394a50e9f02ece411674fb3f398ae323e685b7a14f9c7b85538aa33a30423`, `application/json` payloads, your audience, and the two pinned keys, and **check `appId` in your handler** (the layer cannot: it opens the seal and knows nothing of apps); `backends/crates/sms-webhook/src/lib.md` has the exact snippet and `backends/crates/sms-webhook/tests/sealed_delivery.rs` runs it.

[`examples/node/webhook-receiver`](../examples/node/webhook-receiver) is a complete, correct implementation of all three for a sealed endpoint. Its opener is checked in CI against a delivery the gateway's own sealer produced, in two languages, and against a live `sms-worker` in a separate process.

### HMAC mode

An `hmac` endpoint's deliveries are what they have always been. The body is the four-field envelope (`id`, `type`, `occurredAt`, `data`: no `eventId`, `appId` or `endpointId`), and four headers carry the rest:

```text
X-Sms-Event:      message.delivered
X-Sms-Event-Id:   c8f2a1...            (the dedupe key, signed)
X-Sms-Timestamp:  1753699200
X-Sms-Signature:  v1=<hex>[,v1=<hex>]  (the second value only during a rotation)
```

**Redirects.** An `hmac` delivery follows redirects as it always has (up to ten, a `307` or `308` re-sending the signed body), so a receiver behind a redirect keeps working; the signed body and signature travel to wherever the redirect points, so keep the redirects of a receiver you register under your control. A `sealed` delivery never follows one: a redirect is a failed attempt, and the URL is fixed on the endpoint.

**Nothing about an `hmac` delivery changed when the sealed mode arrived**, whatever the endpoint's secret is: the bytes, the headers and the signature are what a receiver written against the first version verifies. That includes an old endpoint whose secret is short or empty, which is still signed with it; vsms logs a warning naming such an endpoint, and the fix is `rotateWebhookSecret` (twice when the secret is empty), after which the new secret has to reach your receiver.

Three obligations on a correct `hmac` receiver:

1. **Verify the signature.** HMAC-SHA256 over `v1\n{timestamp}\n{eventId}\n{sha256(body)}`, with the **raw request bytes** in the hash and the endpoint's secret as the key, compared in constant time. During a rotation window `X-Sms-Signature` carries **two** `v1=` values, current secret first: accept if *either* verifies against *any* secret you hold. There is no freshness window in the scheme (the timestamp is signed, so a tampered one fails, but a captured request verifies at any later time); dedupe is what stops a replay being acted on twice.
2. **Dedupe on `X-Sms-Event-Id`.** Delivery is at-least-once. You will eventually see a duplicate.
3. **Ack fast, process after.** Return 2xx immediately; slow handlers trip the endpoint's circuit breaker and get retried.

The Rust and Node SDKs open sealed deliveries only. [`examples/node/webhook-receiver`](../examples/node/webhook-receiver) serves either mode (`WEBHOOK_RECEIVER_MODE=hmac`), and its `src/signature.ts` is a from-scratch verifier whose results are cross-checked in CI against the Rust implementation and against `openssl` (`backends/crates/sms-webhook/tests/fixtures/cross_language_vectors.json`), three independent implementations agreeing, not one asserting.

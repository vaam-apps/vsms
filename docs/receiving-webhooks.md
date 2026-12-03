# Receiving webhooks

This page is section 7 of [Integrating with vsms](integrating.md).

## 7. Receiving webhooks

Delivery is push, not poll. An operator registers a `WebhookEndpoint` for your `App` in the admin console — **you cannot create one yourself**: it requires an `owner`/`admin`/`developer` human role. Ask for one; the fields that matter to you are the URL, **how deliveries are authenticated** (the delivery mode, below), the event types, and whether the recipient MSISDN is masked. An `hmac` endpoint's URL is any URL. A **`sealed`** endpoint's URL must be one a delivery can be sealed for, because the seal binds its path as the route: `http` or `https`, no credentials, no query, no fragment, no `{`, `}` or `%` in the path, and an ASCII host (an internationalised name is written in punycode).

### Events

The events a delivery carries, in either mode (`type` in the envelope):

`message.accepted` · `message.submitted` · `message.delivered` · `message.failed` · `message.expired` · `message.uncertain` · `message.cancelled`

**There is no `message.undelivered`, `message.queued`, `message.routed`, or `message.rejected` event.** If you need to know about a `rejected` message, read it back over REST — a webhook will never tell you.

### Choosing a delivery mode

An endpoint is delivered to in one of two modes, chosen when it is created. Both are available unless the deployment has switched `hmac` off (below).

|                                 | `sealed` (recommended)                                                                      | `hmac` (legacy)                                                               |
| ------------------------------- | ------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------- |
| How a delivery is authenticated | A request signed with the gateway's own key                                                 | `X-Sms-Signature`, HMAC-SHA256 under a secret shared with you                 |
| What you hold                   | The gateway's two **public** keys, an audience, your endpoint id and app id: nothing secret | The endpoint's secret (and the previous one during a rotation)                |
| What you run                    | The Rust or Node SDK's `WebhookOpener`, or a cratestack `EnvelopeLayer`                     | Your own HMAC check (the scheme is below; no SDK ships one)                   |
| Rotation                        | None of your own: the gateway key's rotation is the one every receiver already follows      | `rotateWebhookSecret`; the old secret keeps verifying until the next rotation |
| Existing endpoints              | New ones                                                                                    | **Every endpoint that existed before the sealed mode is `hmac`, unchanged**   |

**Use `sealed` for anything new**, and for any receiver that can run an opener: you hold nothing secret, so a leaked database or backup cannot forge a delivery to you. Keep `hmac` for a receiver that already verifies `X-Sms-Signature` and has not moved yet; `hmac` is a legacy mode that a deployment can switch off (below), so plan the move. Moving an endpoint is the `switchWebhookDeliveryMode` procedure, called by an operator (`owner`, `admin` or `developer`, with `webhook:manage`): `POST /$procs/switchWebhookDeliveryMode` with `{"args": {"endpointId": "<id>", "mode": "sealed" | "hmac", "audience": "<your audience>"}}`. It validates first, answers `422` with the reason where a raw `PATCH` would be refused by the database (as a `500`), and does the bookkeeping:

- to `sealed`: `audience` is required (and must be free: a taken one is `409`), the endpoint's URL must be one a delivery can be sealed for (an `hmac` endpoint registered with a query string cannot move until its URL changes), and the secret, previous secret and rotation stamp are cleared.
- to `hmac`: send no `audience` (it is refused and the endpoint's own is released); a new secret is minted server-side and returned in the answer, and your receiver must be given it, because a sealed endpoint held none to reuse.

Switching to the mode the endpoint is already in is refused. Creating an endpoint takes the same fields: `deliveryMode` is required, a `sealed` one names its `audience` and an `hmac` one carries its `secret` (at least 32 characters; the console generates `whsec_` and 64 random hex characters, and so should a client; `rotateWebhookSecret` and `switchWebhookDeliveryMode` mint every later one). An `hmac` endpoint's secret is returned to the operator roles that can write the endpoint, and is redacted from the audit history. (A raw `PATCH` of `deliveryMode` is still accepted by the generated route for an operator who moves every column in step, with the endpoint's `If-Match`; one that does not breaks a CHECK of the database and is answered `500`, not `422`. Use the procedure.)

### When the deployment has switched `hmac` off

Which ways of authenticating a deployment accepts is its operator's choice (`auth.methods`, [`architecture.md`](architecture.md) section 4.9), and **a deployment that serves one application, vaam, permits only `keypair`**. Ask the gateway, with no credential:

```bash
curl -s https://<gateway>/.well-known/vsms-auth     # {"methods":["keypair","hmac_webhooks"]}
```

The list is what the deployment offers: `hmac_webhooks` is in it when `hmac` endpoints are allowed. When it is not:

- creating an endpoint with `deliveryMode: hmac`, updating one to `hmac` or giving it a `secret` or `previous secret`, `switchWebhookDeliveryMode` to `hmac`, `rotateWebhookSecret` and `replayWebhookAttempt` of an `hmac` endpoint's attempt all answer **`422`**. The envelope's `code` is `VALIDATION_ERROR` (every `422` has it); **match the message, which starts with `auth_method_disabled:`**. Nothing is written (a replay would only reset the attempt to `pending`, where nothing claims it). A `sealed` endpoint is created, updated, switched to, replayed and deleted as ever, and so is any change to an `hmac` endpoint that touches neither its mode nor a secret (deactivating it, say).
- **nothing is sent to an `hmac` endpoint that already exists.** Its attempts stay `pending`: no worker claims them while the method is off, so nothing is written to them. They are not counted toward the endpoint's `maxAttempts` and do not open its circuit breaker, because no request was made, and once the deployment permits `hmac` again they are delivered, with every try they had. The way out is to move the endpoint to `sealed` (above): the attempts that waited are then delivered sealed, and its receiver gets deliveries it can open.

`machine_tokens` is in the list only when the deployment also serves the OpenID Provider (below), and then the API accepts its tokens; `human_login` (a person's password sign-in to the console, served when its block and `op:` are written) is listed when the deployment serves it, and then the API also accepts that person's access token: as the person, with the role their row says, and never as an `owner` or an `admin` (those answer `403` and act only from a paired console key).

### Machine clients and tokens

When `GET /.well-known/vsms-auth` lists `machine_tokens`, the deployment serves an OpenID Provider (`/token`, `/jwks.json`, `/.well-known/openid-configuration`). Its operator makes you a *token client* with `sms-gateway provision-client`, which hands you an `appc_…` `client_id` and an RSA private key **once**; vsms keeps only the public key, so there is no client secret anywhere. You prove the key with a signed assertion (RFC 7523, `private_key_jwt`) and get a 15-minute RS256 access token for the scopes you were provisioned with. There is no refresh token: ask again. The grant is `client_credentials`, and the discovery document says so.

**The API accepts the token as a bearer.** Send it as `Authorization: Bearer <access_token>` on any route, with `Content-Type: application/json` and no signature. What you get back is plain JSON: **a token caller's answers are not sealed**, so there is nothing to verify against the gateway's key, and there is **no contract-lock `426`** either, which only a sealed exchange can earn. What the token may do is read from the database on every request, not from the token: your `OauthClient` must be active and linked to an active, unretired `AppClient`, and the scopes you act with are those your client's `AppClient` holds **and** the token client was provisioned with (a scope on only one of the two is never granted), **narrowed** by the token's `scope` claim when it has one (a scope you do not hold is not granted by naming it). `console:pair` never rides a token, so a token cannot pair a console key. Your token's `aud` must contain your own `client_id`, which is what `/token` stamps unless you ask for another audience (a token for another resource is not one for this API). Any refusal, whatever is wrong with the token, is the same `401` with the same body as a bad signature, and an `Authorization` header beside a signed request is a `400`: send one credential. A token and a key of the same client share one rate-limit bucket and one `Idempotency-Key` namespace. A deployment that lists `machine_tokens` but not `keypair` refuses a signed request with a `415` and, until VSA-5, will not register a key or pair a console (`422`, `auth_method_disabled`). A deployment that does not list `machine_tokens` has no `/token` at all (a plain 404), a bearer there is a `401`, and `provision-client` refuses with `auth_method_disabled`.

### Sealed mode

This mode is on its own page: [sealed mode](webhook-signing.md#sealed-mode).

### HMAC mode

This mode is on its own page: [HMAC mode](webhook-signing.md#hmac-mode).


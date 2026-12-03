# Console pairing: the key's life, theft, configuration and provisioning

This page is a part of [console pairing](console-pairing.md).

## The key's life

```mermaid
stateDiagram-v2
    [*] --> none: first visit
    none --> pending: key made, QR shown
    pending --> paired: gateway answers 200
    paired --> ended: expired (30 days) or revoked
    paired --> clock: refused or expired while the clock is wrong
    clock --> paired: the clock is corrected
    clock --> none: the person chose "pair again"
    paired --> none: unpaired here
    paired --> none: revoked here
    ended --> none: wiped
    none --> pending: re-pair, a fresh key
```

`lib/key-lifecycle.ts` joins IndexedDB, the gateway and the clock: *none* (no key), *pending* (a key
the gateway has not accepted), *paired*, *ended* (accepted once, refused now, or past its 30 days on
the clock alone, on a clock that is right), *clock* (a refusal or a local expiry while this computer's
clock is off by more than the warning threshold, so it may be the clock's doing and not the key's; the key
is left alone), *unreachable* (the gateway could not be reached, which must never read as "not paired" and
send a person with a good key to make a new one).

- **Show it.** `/console` ("This console", under Admin) shows who the key speaks as, its RFC 9679
  thumbprint (`lib/thumbprint.ts`, SHA-256 of the key's CBOR map, **not** of the raw point), when it
  was paired and when it expires, with a warning in the last seven days. The account block shows
  "Paired, 12 days left" everywhere. A console that is not paired shows the pairing page.
- **Re-pair after expiry.** A key is never extended. When it ends (on a clock that is right) the page
  says so and `/pair` wipes it and makes a fresh one. A key held by a wrong clock is never wiped
  automatically: the gate and `/pair` say the clock is off and offer "Pair this console again", and only
  that action deletes the key.
- **Revoke** calls `revokeConsoleKey` on the user's own key, then forgets it: the gateway stops
  accepting it everywhere. **Unpair** only wipes the IndexedDB key; the gateway's row stays until it
  expires or is revoked elsewhere, which the confirmation says. Both ask inline first.
- **Clock.** Every sealed request carries its signing time and the gateway refuses one more than five
  minutes off its own clock. A laptop with a wrong clock looks "unpaired" (the same unsigned 401), so
  the console measures its clock against the server's `Date` header (`lib/clock.ts`), the pairing page
  says so past two minutes, and the key's status reads a refusal on such a clock as `clock`, not `ended`.

## What a stolen browser profile gets

The private key cannot be copied out of the profile as bytes, but a script running *on a page of this
console* can ask it to sign while the page is open. So the exposure is: use of the key by code that runs
in the page, for the key's remaining life, as an `admin`. It is bounded by the 30 days, by role (never
`owner`: an owner can only be enrolled from the command line, and a linked owner is refused by
`registerConsoleKey`), by revocation from any other paired console, and by the fact that the gateway
re-checks the key, the user's `active` flag and the role on every request. What this change does **not**
add is a per-request Content-Security-Policy (`script-src 'self' 'wasm-unsafe-eval'` with a nonce), the
control that keeps injected script out of the page. The static hardening headers are set
(`next.config.ts`); the policy is the follow-up, and the wasm and the `public/sealer/` layout were
chosen so it can say `script-src 'self'` without `unsafe-eval` beyond WebAssembly.

## Configuration

| Variable                          | Where  | What                                                                      |
| --------------------------------- | ------ | ------------------------------------------------------------------------- |
| `SMS_API_URL`                     | server | the gateway's origin, no path; with `https:`, all three certificate paths |
| `SMS_API_CLIENT_CERT_PATH`        | server | mTLS client certificate from the console's process to the gateway         |
| `SMS_API_CLIENT_KEY_PATH`         | server | its key                                                                   |
| `SMS_API_CA_PATH`                 | server | the CA that signed the gateway's certificate                              |
| `SMS_ENVELOPE_SERVER_KEY_CURRENT` | server | the gateway's current sealing public key (`sms-gateway server-keys`)      |
| `SMS_ENVELOPE_SERVER_KEY_NEXT`    | server | the next one; must differ                                                 |
| `SMS_COMPOSER_KEY_FILE`           | server | Ed25519 PKCS#8 PEM of the composer's service key (optional)               |
| `MESSAGE_STREAM_POLL_MS`          | server | the Messages screen's poll window; the other tuning values are unchanged  |

The server keys reach the browser as props from the root layout, which opts out of static rendering
(`connection()`), so a build never bakes one environment's keys into an image promoted to another.

## Provisioning the composer's key

`docs/runbooks/deployment.adoc`, "The composer's key", is the procedure. In short: generate an Ed25519
key (`openssl genpkey -algorithm ed25519`), register its public half with `sms-gateway register-client
--app <slug> --client-name console-composer --scope sms:send --scope sms:read --public-key <base64url>`,
and mount the PEM at `SMS_COMPOSER_KEY_FILE`. The private half never reaches vsms. The console's scope
picker deliberately does not offer `console:pair` (the gateway refuses it everywhere but the command
line, `backends/crates/sms-api/src/pair_scope.md`).

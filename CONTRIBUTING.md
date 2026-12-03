# Contributing to vsms

Six rules constrain everything else. Each is a default with named exceptions, and the exceptions are the interesting part. The full reasoning is in [docs/architecture.md](docs/architecture.md); this file is the version you should have in your head during review.

---

## R1 — All data access goes through CrateStack delegates. Never raw `sqlx`

The generated `Cratestack` runtime is the only way application code touches the database.

```rust
db.message().find_many().where_expr(...).order_by(...).limit(n).run(&ctx).await?
db.message().update(id).set(input).if_match(version).run(&ctx).await?
db.job().create(input).run_in_tx(&mut tx, &ctx).await?
```

No `sqlx::query!`, no `query_as`, no `query_scalar`, no `raw_sql`.

This is not stylistic. Going through the delegates is what keeps four guarantees switched on, and raw SQL bypasses all four silently:

- **Row-level policy.** `@@allow` compiles into SQL predicates appended to your `WHERE`. A raw query is unscoped — it sees every app's messages and every soft-deleted tombstone.
- **Audit.** `@@audit` rows are written inside the mutation's transaction. A raw `UPDATE` produces no audit entry, so the trail develops holes exactly where someone worked around the framework.
- **Events.** `@@emit` writes the outbox row in the same transaction. A raw `UPDATE` moving a message to `delivered` fires no `message.delivered` webhook — the customer is never told.
- **Optimistic locking and soft delete.** `@version` bumping and `deleted_at IS NULL` scoping happen in the delegate layer, not in the database.

A raw query against `messages` is therefore not the same query written by hand. It is a different query with four safety properties removed.

### The named exceptions

The table is on its own page: [the named exceptions](docs/raw-sql-exceptions.md#the-named-exceptions).

## R2 — State transitions are proposed by Rust and decided by Postgres

Legal edges live in `message_state_transitions` and `job_state_transitions`. `BEFORE UPDATE` triggers reject everything else with SQLSTATE `SM001`. Application code never assumes a transition is valid because it checked first.

Three reasons this lives in the database, in ascending order of how much they will matter to you:

1. **Every writer is covered** — a migration script, a psql session at 2am, an admin route someone forgot to lock down, a service written by someone who never read this file. Rules that live only in application code are enforced only for callers who use that code.
2. **It closes races `@version` leaves open.** Optimistic locking tells you the row changed; it does not tell you the *new* state is one you may move from. A cancel and a submit racing on the same message can both pass their version check in different transactions. Only one passes the trigger.
3. **The machine is legible.** `SELECT * FROM message_state_transitions` is the authoritative answer to "can a message go from X to Y", and adding an edge is a reviewed migration rather than a code change buried in a match arm.

Terminal states are simply rows with no outgoing edges, so terminality is data rather than a branch someone can forget.

**When you touch a state machine:** update the transition table in a migration, update the Mermaid diagram in the design doc, and make sure `state_machine_parity` still passes. Map `sqlstate = 'SM001'` to `CratestackError::Conflict` so it surfaces as `409`, not `500`.

**Alert on any non-zero `SM001` rate in production.** In a correct system it is flat zero — the trigger is a backstop, not a control path. A non-zero rate means the code and the transition table disagree, and it will tell you before a customer does.

---

## R3 — Nothing that must be written can be `@server_only`

`@server_only` excludes a field from **both** create and update inputs, so under R1 such a field can never be populated at all. It is for columns the database owns, not for secrets you write.

Field secrecy comes from model-level `@@allow`, or from keeping the secret out of this database entirely. `Provider.credentialRef` is a *pointer* (`vault://...`), not a credential, which is why it is safe as a plain column. When the framework won't let you hide a field, arrange for the field not to be worth hiding.

Related, and easy to get wrong: **`@pii` and `@sensitive` redact audit snapshots only.** They add no serde attribute, so a `@sensitive` field is still returned by `GET /messages/{id}`. They are not confidentiality controls.

---

## R4 — The admin console is optional. The backend must run without it

**Some deployments will ship the backends only, with no admin surface at all.** That is a supported configuration, not a degraded one, and it is a hard rule rather than a preference: a client integrating vsms as a delivery backend behind their own product has no use for this console, and may have a policy reason not to expose one.

Concretely, for any change:

- **No server-side code may depend on the console existing.** `backends/crates/` and `backends/apps/` reference `frontends/apps/admin/` only in comments today, and that is the invariant — a Rust file that needs a value only the console produces is a violation. `sms-gateway serve` must start, serve, and pass its health checks with no console deployed anywhere.
- **Every operator action must be reachable without a browser.** This is what makes the rule survivable rather than aspirational. `register-client`, `pair-console-key`, `provision-user`, `seed-dispatch` and `record-route-validation` exist as `sms-gateway` subcommands for exactly this reason. If you add a console screen that performs an action no CLI subcommand can perform, you have made the console load-bearing — add the subcommand in the same change.
- **Deployment must be able to omit it.** The Helm chart and the compose stack must both bring up a working gateway + worker + migrate with the console switched off, and nothing console-specific may be a hard-`required` value in that configuration. The console's two keys (`SMS_COMPOSER_KEY_FILE`, and the gateway's public sealing keys it pins) and its `ConsoleKey` rows are console-only concerns; a backend-only install must not need any of them.
- **A backend-only deployment must still be observable and operable.** Metrics, alerting, the DLR endpoint, webhooks and the audit trail are backend concerns and must not degrade. The console is a *view* onto this system, never a component of it.

The test to apply when reviewing: *if the console were deleted from this repository entirely, would this change still work?* If the answer is no, the change is wrong, not the rule.

**Closed 2026-08-14 (#233):** the deployment layer now satisfies this rule too. `deploy/charts/vsms/values.yaml` gates the whole `admin` controller (and its Service) behind `admin.enabled` (default `true`, so an existing install is unaffected) — `helm template --set admin.enabled=false` renders with no console-only value set, and `admin.enabled=true` still hard-`required`s them; see `deploy/charts/vsms/templates/common.yaml`'s own comment for the mechanism (values.yaml itself is never templated as a whole, so the toggle has to mutate the merged values before `bjw-s.common.loader.generate` runs). `deploy/docker-compose.yml`'s `admin` and `caddy` both carry `profiles: [console]`, opt-in via `--profile console`; a bare `docker compose up` brings up postgres, migrate, sms-gateway, sms-worker, backup and prometheus only. See `docs/runbooks/deployment.adoc`'s own "Backend-only deployment" section for a real, driven-end-to-end proof, not just a rendered template.

---

## R5 — Helm charts are built on `bjw-s` common ≥ v4, as one umbrella chart

Kubernetes packaging goes through the [`bjw-s` common library chart](https://bjw-s-labs.github.io/helm-charts), version **4 or newer**, and vsms ships as **one umbrella chart** containing several controllers — not a chart per service.

Both halves are load-bearing:

- **`bjw-s` common ≥ v4, not hand-written manifests.** A `Deployment`, `Service`, `Ingress`, `ServiceAccount` and probe set written by hand is a few hundred lines of YAML per service that nobody reviews carefully and every service copies from the last one. The library chart makes a controller a values entry. Version 4 is the floor because its `controllers`/`route` schema is what this chart is written against; v3 and earlier use an incompatible shape, so "upgrade the dependency" is not a mechanical bump.
- **One umbrella chart, not one chart per service.** `sms-gateway`, `sms-worker`, `admin` and the migrate/seed jobs are a single deployable unit with one shared database, one migration ordering, and one set of secrets. Splitting them into separate charts means a released version number that cannot express "these four things go together", and an operator installing four releases that must agree on `DATABASE_URL`, the hash pepper and the OP issuer. One release, several controllers — the same shape the compose stack already has.

Do not add a second chart. Do not hand-roll a manifest that the library chart can express. If the library cannot express something, say so in the PR with the specific limitation, rather than quietly forking into raw YAML.

`deploy/charts/vsms/Chart.yaml` currently pins `common` at `4.6.2`. Note it is a **classic HTTP repository dependency, not an OCI one** — no OCI reference for the library chart exists, verified against the GHCR API and bjw-s-labs' own release workflow rather than assumed. That is recorded in the chart's own comments; don't "modernise" it to `oci://` without checking that again.

R4 applies here too: whatever this chart grows, installing it with the console switched off must remain possible.

---

## R6 — UI architecture: pages compose, smart components decide, dumb components style

A view file contains **no CSS classes**. Not a `className`, not a `cn(...)`, not a hoisted `const COL_ID = "hidden lg:table-cell"` (four exist today in `frontends/apps/admin/app/jobs/jobs-screen.tsx`), not a `styles.ts` module of class strings. Classes live in dumb components and nowhere else.

- **Pages** (`frontends/apps/admin/app/<route>/page.tsx`) compose smart and dumb components. No markup, no classes, no fetching.
- **Smart components** (`<name>-screen.tsx`) hold data fetching, mutations, permissions, URL state and handlers — and render dumb components. No markup, no classes.
- **Dumb components** own markup, classes, CVA variants and iteration, and know nothing about where their data came from — three places, not one: the external `@vaam-apps/ui` package (published to npm, changed in its own repo, consumed here at a version range) when shared across products, `frontends/apps/admin/components/**` when app-wide but too vsms-specific for a public library (`status.ts`, `msisdn-display.tsx`, `encoding-preview.tsx`), or `frontends/apps/admin/app/<route>/components/**` when route-local. `cargo xtask r6` only scans `frontends/apps/admin/app`, so the app-wide middle layer is not mechanically guarded — enforced in review only.

The stack exists to make this cheap: Tailwind supplies atoms, DaisyUI factorises them into semantic component classes, CVA turns variants into a typed table, and `clsx` + `tailwind-merge` compose the rest. A long class string means a DaisyUI component class or a CVA variant is missing, not that more atoms are needed.

**No hardcoded configuration in a component.** A tuning value is configuration: `REFETCH_INTERVAL_MS` is currently duplicated across four screens (`5000` in jobs/workers/webhooks, `15_000` in dashboard) and cannot be changed without a rebuild. `MESSAGE_STREAM_POLL_MS` in `@vsms/env` is the pattern to follow — validated at boot, defaulted in one place.

**Avoid `useState`.** URL/filter state belongs in `nuqs` (keeping tables shareable), server data in tRPC/react-query (never mirrored into local state), forms in `react-hook-form` + `zod`, non-rendering values in `useRef`, and grouped transitions in `useReducer`. `useState` is fine for an ephemeral toggle inside a dumb component; anything else needs a sentence in the PR explaining which of the above was considered.

**Enforced by `cargo xtask r6`** (`just r6`, and a step in CI's engineering-rules job). It hard-fails on the three unambiguous cases — a `className`/`cn(` in a view, a Tailwind-variant string literal in a view, raw HTML markup in a `*-screen.tsx` — and *reports without failing* on `useState`, because R6 permits it for ephemeral presentational state and asks for a sentence in the PR instead. It cannot see a dumb component that fetches its own data, and it classifies views by filename. Read the module doc in `.xtask/src/r6_ui_layers.rs` before assuming a passing run means R6 is satisfied.

Full statement, with the layer table and the reasoning, is in `AGENTS.md`'s own R6 section.

---

## Changing the schema

This section is on its own page: [changing the schema](docs/changing-the-schema.md#changing-the-schema).

## Schema constraints that are not obvious

This section is on its own page: [changing the schema](docs/changing-the-schema.md#schema-constraints-that-are-not-obvious).

## Pull request titles are conventional commits, and the release depends on it

This section is on its own page: [pull request titles and releases](docs/releasing.md#pull-request-titles-are-conventional-commits-and-the-release-depends-on-it).

## Releasing

This section is on its own page: [pull request titles and releases](docs/releasing.md#releasing).

## Docs↔skills parity

A change lands in three places, or it has not landed: the code, its docs (the
module's `.md` sidecar, `docs/architecture.md` when the spec moves, the
runbooks), and the agent skills in
[vaam-apps/vsms-skills](https://github.com/vaam-apps/vsms-skills). Those skills
brief the agents that work on vsms, and an agent does not merely trust a stale
skill: it acts on it, in every session that loads it.

- **Which skill a change touches:** the routing table in vsms-skills,
  [`skills/vsms-docs-skills/references/skills-parity.md`](https://github.com/vaam-apps/vsms-skills/blob/main/skills/vsms-docs-skills/references/skills-parity.md).
  For example, `frontends/**` goes to `vsms-console`, and a trap you only found
  by running it goes to `vsms-troubleshooting`.
- **The gate:** vsms-skills' `node tools/verify-coverage.mjs <path-to-vsms>`,
  run by that repository's CI on every push and daily against this
  repository's `main`. It fails in both directions: a documentation page no
  skill covers, and a path a skill claims that no longer exists here. Green
  means every page is *claimed*. It cannot read prose, so it never means the
  claiming skill says anything *true*. That part is the reviewer's.
- **In the pull request:** open the vsms-skills PR alongside this one and link
  the two. State what happened to each companion in the template's
  "Companions" section: a link, or `n/a — <reason>`. A bare "n/a" is an
  omission, not a decision.

## Pull requests

- CI must be green: migrations apply to an empty database, the state-machine test passes, the R1 lint passes.
- A schema change includes its migration and a note in the design doc if it changes a decision.
- New raw-SQL exceptions need the reasoning in the PR description, not just the allowlist edit.
- If you hit a new framework constraint, add it to §2.0 with the exact error text. That table is the most valuable thing in the repository for whoever comes next.
- State the companions, docs and vsms-skills, in the template's "Companions" section (see [Docs↔skills parity](#docsskills-parity)).

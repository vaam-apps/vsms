# Console redesign: build order and risks

This page is sections 7 and 8 of the [console redesign](console-redesign.md).

## 7. Build order

Sequenced so agents can work in parallel without editing the same file, and so
nobody builds a screen against a shell that hasn't landed yet.

**Phase 0 — tokens and shell (one agent, blocking, must land and typecheck before
Phase 1 starts):**
- `frontends/packages/ui/src/styles/theme.css` — delete the light theme (D9), rewrite the
  radius scale (D8).
- `frontends/packages/ui/src/components/primitives/theme-toggle.tsx` — delete.
- `frontends/packages/ui/package.json` — **add** `@headlessui/react`, `class-variance-authority`
  (`cva`), `@uidotdev/usehooks` (D3–D6, D11, D12). **Correction, found landing
  Phase 0: do not remove the `@radix-ui/*` packages here.** The line below this
  one originally said "swap Radix packages for `@headlessui/react`" — that's
  wrong for this phase specifically: nine primitives still `import` from
  `@radix-ui/*` and aren't ported until Phase 1 (Bucket A), so removing the
  dependencies now breaks `pnpm --filter @vaam-apps/ui typecheck` for Phase 0 itself,
  which is exactly the gate this phase has to pass before Phase 1 can start.
  Every `@radix-ui/*` entry stays in `package.json` through Phase 0; Phase 1's
  Bucket A removes each one as it ports the primitive that uses it (D3–D6).
- New: `frontends/apps/admin/app/console-shell.tsx`, `frontends/apps/admin/app/nav-groups.ts` (§4 as data),
  `frontends/packages/ui/src/components/primitives/side-nav.tsx` (§6.2).
- `frontends/apps/admin/app/layout.tsx` — wrap in `ConsoleShell`.

**Phase 1 — primitives, three independent buckets (parallel, after Phase 0):**
- **Bucket A — Headless UI ports** (owns every file in the "Port"/"Rebuild" rows
  of §5 whose current basis is Radix): `dialog.tsx`, `dropdown-menu.tsx`,
  `label.tsx`, `popover.tsx`, `select.tsx`, `tabs.tsx` (+ new `ValueTabs`
  adapter, D18), `tooltip.tsx` → DaisyUI (D5), `separator.tsx` → plain div (D6).
- **Bucket B — CVA/DaisyUI refresh, no Radix involved** (owns `button.tsx` per
  §6.3, `badge.tsx`, `card.tsx`, `input.tsx`, `textarea.tsx`, `table.tsx` per
  D16, `skeleton.tsx`, `toast.tsx`): zero overlap with Bucket A's files.
- **Bucket C — drawer semantics** (owns `drawer.tsx` per §6.4 only): the
  narrowest bucket, one file, can land independently of A and B.

These three buckets touch disjoint files inside `frontends/packages/ui/src/components/
primitives/`, so they can run as three parallel agents with no merge conflicts;
`index.ts` re-exports are additive per file and merge cleanly.

**Phase 2 — screens, grouped by §4's IA (parallel, after Phase 0 + Phase 1 all
land and `frontends/packages/ui` typechecks clean):**
- **Agent "Messaging"** owns `frontends/apps/admin/app/page.tsx` (composer), `frontends/apps/admin/app/
  messages/**`, `frontends/apps/admin/app/simulator/**`.
- **Agent "Delivery"** owns `frontends/apps/admin/app/providers/**`, `frontends/apps/admin/app/routes/**`,
  `frontends/apps/admin/app/sender-ids/**`, `frontends/apps/admin/app/webhooks/**` — this is also the agent
  that builds the first real Quick/More-detail drawer pairs (§3), since every
  screen in this group needs one.
- **Agent "Operations"** owns `frontends/apps/admin/app/jobs/**`, `frontends/apps/admin/app/workers/**`,
  `frontends/apps/admin/app/opt-outs/**`.
- **Agent "Admin"** owns `frontends/apps/admin/app/apps/**`, `frontends/apps/admin/app/users/**`, `frontends/apps/admin/app/
  audit-log/**`, `frontends/apps/admin/app/settings/**`.
- **Agent "Dashboard+Gallery"** owns `frontends/apps/admin/app/dashboard/**` and `frontends/apps/admin/app/
  gallery/page.tsx` last, specifically because the gallery page is the one
  file that imports and exercises *every* `@vaam-apps/ui` export — it is the natural
  final visual-QA surface, not a screen to build early.

Each screen agent only ever imports from `@vaam-apps/ui`/`@vsms/gateway`/`@vsms/hooks`
— never from another screen file — so these five run with no collision risk
once Phases 0–1 are stable. `console-nav.tsx`'s per-screen header block (the
`LINKS` array duplicated ad hoc across files, per its own module doc) is deleted
entirely in Phase 0/2 in favor of `ConsoleShell` — no screen should still
hand-roll a `<header>` nav after Phase 2.

**Phase 3 — gate.** `pnpm --filter admin --filter @vaam-apps/ui typecheck`, `pnpm
--filter admin build`, Biome check, and a manual pass through `/gallery` plus one
screen per IA group against this document's §1 reference lock (does the sidebar
match the LottieFiles structure? does the rounding match D8's register? does
every drawer resolve to exactly one of the two weights in §3?).

---

## 8. Risks

**What must survive completely untouched — this is not chrome, it is behavior a
redesign can silently regress if a screen gets rewritten instead of re-skinned:**

- **`messages-screen.tsx`'s live-reconciliation mechanism** — the self-scheduling
  long-poll loop (deliberately *not* `useQuery({ refetchInterval })`, because that
  combination was found live to stall after 1–2 calls), the `applyEvent` merge
  rules (in-place update never moves a row; scroll-position-gated buffering vs.
  direct insert; the sticky "N new" pill), and the cross-app visibility banner
  text. A screen agent re-skinning this file must preserve every `useRef`/`useEffect`
  in it verbatim and change only JSX/class names. Re-implementing "the same
  behavior" from scratch is exactly how the original `refetchInterval` bug would
  reappear.
- **`frontends/packages/gateway/src/request-credential.ts`'s `AsyncLocalStorage`-based
  per-request human-token forwarding**, and the two documented, deliberate
  exceptions to it (`client.ts`'s `sendMessage`/`previewMessage`, `messages.ts`'s
  `listMessagesForStream`) — nothing in this redesign touches `frontends/packages/gateway`
  at all, but a screen agent adding a *new* data-fetching call must resolve the
  token the same implicit way every existing call does, not import
  `getMachineAccessToken` by hand "for simplicity."
- **Layer-2 permission gates** (`require_permission` server-side, and each
  screen's own handling of a `403` — e.g. `providers-screen.tsx`'s real, proven
  `missing required permission "provider:update"` failure surfaced on screen, not
  swallowed). A rebuilt edit drawer must keep surfacing that exact failure mode,
  not silently retry or hide it.
- **`status-tokens.ts`'s eleven-state (message) / six-state (job) / five-state
  (attempt) semantics** — family, hue, glyph, and attention (quiet/loud) per
  state are a correctness artifact tied to real state-machine behavior
  (`uncertain` is not `failed`; a job's `failed` is retryable, its own `failed`
  is not styled like a message's terminal `failed`). §5 already scopes every
  status component to "class pass only" for exactly this reason — no build agent
  may change a hue, glyph, or family assignment as part of a visual refresh.
- **`nuqs` URL-state filters** on the Messages screen and any other filterable
  table — these are shareable/bookmarkable URLs today; a rebuild must not
  silently move filter state into component-local `useState`.
- **The OIDC login flow's PKCE/state/nonce cookie handling** (`frontends/apps/admin/middleware.ts`,
  `frontends/apps/admin/lib/oidc.ts`, `frontends/apps/admin/app/api/auth/**`) — entirely outside `frontends/packages/ui`
  and the route screens this document scopes, and must stay that way; the
  `/login` page itself (§4, not in the nav) gets only a visual pass, never a
  logic change.

**What could plausibly break if not handled deliberately:**

- **The D8 radius change is a deliberate, intended visual break from what
  shipped before, not a risk to be managed.** It replaces the prior 2px
  "restrained, data-forward" register outright, on this project's own
  standing hard-cutover convention. Phase 3's manual QA pass still checks it
  against the reference lock (§1.1/§1.2/§1.5) — the bar is "does this match
  what LottieFiles/Column/Polar actually show", not "does it look rounded"
  in the abstract — but the check is about fidelity to the reference, not
  about how far the number moved from 2px.
- **D10's `locale` removal touches four components' public API**
  (`StatusPill`, `StateTimeline`, and transitively `JobStatusPill`/
  `AttemptStatusPill`) — this is a breaking change to `@vaam-apps/ui`'s exports.
  Every call site across all five Phase-2 screen groups must be grepped and
  updated in the same change that removes the prop, not left to fail silently
  Deleting `labelFr`/`tooltipFr` from the tables in the same change is what
  makes this safe rather than merely tidy: with the fields gone, a call site
  still passing `locale` or reading a French label is a **compile error**,
  where leaving them would let a missed call site keep compiling against data
  no longer reachable through any UI path. Do the deletion and the prop
  removal together, in one commit, and let `tsc` enumerate the call sites
  rather than trusting a grep.
- **D11's CVA migration must produce byte-identical class output** for the
  existing four components it touches (`button.tsx`, `badge.tsx`, and by
  extension anything composing them) — verified by diffing rendered class
  strings for every existing variant/size combination before merging Phase 1,
  not assumed from reading the `cva()` config.
- **D3's Headless UI `Select`→`Listbox` swap is the largest single API-shape
  change** in the whole primitives migration (§5, D17) — Radix `Select`'s
  `value`/`onValueChange` shape is close enough to `Listbox`'s that a naive port
  may compile but subtly change keyboard behavior (type-ahead, `Escape` handling)
  under Headless UI's own implementation; this needs its own focused manual
  keyboard-nav check in Phase 3, on the Messages-screen state filter
  specifically (the highest-traffic `Select` usage in the product).
- **RESOLVED — tested, not just flagged; a z-index fix was not the answer.**
  This entry originally predicted a z-index layering problem: `vaul` (Bucket
  C) and Headless UI `Dialog` (Bucket A) both portal, and a `Dialog`
  confirmation opened from inside a `MoreDetailDrawer` would need its
  z-index above the drawer's own. That framing was wrong about the actual
  failure mode, found live while building the Routes/Webhooks/Sender IDs
  screens: the nested `Dialog` never gets far enough to have a visible
  z-index problem. `MoreDetailDrawer`/`QuickDetailDrawer` always mount a
  trapped, document-level `@radix-ui/react-focus-scope` `FocusScope`
  (`vaul` never forwards its own `modal` prop down to
  `@radix-ui/react-dialog`'s `Root`, so Radix's default of `true` — and
  therefore the trap — applies unconditionally, regardless of `dimmed`),
  and Headless UI's `Dialog` always portals to a *sibling*
  `#headlessui-portal-root`, outside that trap's container. The trap
  force-refocuses back into the drawer the instant the nested `Dialog`
  tries to move focus into itself, permanently stalling its enter
  transition before it becomes visible at all — a confirmation stuck at
  `opacity: 0` forever, not a z-index collision. Four primitive-level
  fixes were tried and all four reproduced the stuck state; re-verified
  independently on a later pass, live, against the unmodified primitives,
  with the identical result both times, and with two more directions
  (`Dialog`'s own `autoFocus` prop; a nested Radix `Dialog` instead of
  Headless UI's) checked and closed for good — see
  `frontends/apps/admin/app/gallery/components/nested-dialog-in-drawer-regression.tsx`
  for the full writeup, including why the Radix alternative is foreclosed
  by D3 even apart from its own bugs. **The fix is `@vaam-apps/ui`'s
  `InlineConfirm`** (§1.7, §3) — render the confirmation inline inside the
  drawer's own DOM subtree instead of nesting a second portaled, trapped
  overlay. `routes-screen.tsx`, `webhooks-screen.tsx`, `sender-ids-screen.tsx`,
  `apps-screen.tsx`, and `users-screen.tsx` all use it today (consolidated
  onto one shared implementation in #290). No further Phase 3 testing is
  needed for this case; the remaining z-index question (Bucket A's own
  `Dialog` needing an explicit `z-50`-or-higher, since it doesn't inherit
  one from Radix's old convention the way `vaul` still shares) applies only
  to a `Dialog` opened with **no** enclosing drawer, which was never the
  problem case.
- **Mobile-first is a real constraint on every screen agent, not just the
  shell** — five of the eighteen routes (Messages, Jobs, Workers, Providers,
  Routes) are dense multi-column tables; §1.6/§1.4's research answers "how does
  a dense table degrade" only at the pattern level (horizontal scroll inside a
  bordered container, quick-detail drawer instead of more columns), not per
  column-set. Each screen agent in Phase 2 must decide its own table's mobile
  column priority (which 2–3 columns stay visible under 480px, which move into
  the quick-detail drawer) — this document deliberately does not prescribe that
  per-screen, since it depends on each table's own field semantics.

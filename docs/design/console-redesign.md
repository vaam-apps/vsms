# Admin console redesign — research and build plan

Status: **research and planning only.** No component code changed in this PR. This
document is the reference lock and decision ledger later build agents work from —
if a later agent's output disagrees with this document, the document wins; propose
an amendment here first, don't silently drift.

Scope: `frontends/apps/admin/` (18 route directories) and `frontends/packages/ui/` (31 existing components).
Constraints below are the maintainer's own words, verbatim where quoted, and are
non-negotiable.

---

## 0. The hard constraints, as given

1. English only — no i18n layer, no locale switching.
2. Dark theme only — no light theme, no toggle. `theme-toggle.tsx` gets deleted.
3. Side menu per a named reference screen; main container holds the business logic.
4. Drawer for more details — `vaul` (already a dependency, 1.1.2).
5. Quick details — also `vaul`. The difference between the two must be defined
   precisely, not left to feel.
6. Headless UI × TailwindCSS × DaisyUI × rounded shapes.
7. Very little custom CSS — DaisyUI does the work.
8. CVA × clsx × tailwind-merge for variants.
9. ~~`@uidotdev/usehooks` for hook needs.~~ **Withdrawn by the maintainer, 2026-08-14** — see D12. The package is not a dependency of this repo; hook needs are met by hand-written hooks in `@vsms/hooks` or by CSS where the value is a style rather than a value.
10. Mobile-first, throughout.

These override the existing design system's own prior decisions where the two
conflict (see §2, especially the radius and locale entries) — the existing system
was built to an earlier, different brief, and this one supersedes it.

---

## 1. Reference lock

The reference lock is kept in the maintainers' context repository.

## 2. Decision ledger

This section is on its own page: [the decision ledger](console-redesign-decisions.md#2-decision-ledger).

## 3. Drawer vs. quick details vs. dialog vs. page — the actual rule

This is the single most load-bearing decision in this document (constraint 5 asks
for it explicitly), stated as one rule so every future screen answers it the same
way:

> **Dialog** (centered, modal, Headless UI `Dialog`) — an action that needs a yes/no
> answer before anything else can happen, triggered from a screen with **no
> drawer already open**: destructive confirmations (delete, revoke,
> rotate-with-consequence), and short single-purpose forms with no
> sub-navigation (rename, confirm-requeue, "New X" from a toolbar). Always dims
> the background. Never scrolls the page behind it. §1.7.
>
> _Since vaam-apps/vsms#420 (2026-09-24), which moved the console to
> `@vaam-apps/ui` 0.4.0: a dialog whose form has three or more inputs, or whose
> body would scroll on a 375×812 phone, is a `DialogFullScreen`. It is
> full-screen below 640px, with its confirm action in a top bar, and the
> centered dialog from 640px up. Confirmations and one- or two-field forms stay
> centered at every width. Every dialog takes the library's width. The rule and
> its enforcing test are in `AGENTS.md`._
>
> **Inline confirmation** (`@vaam-apps/ui`'s `InlineConfirm`, rendered as the
> drawer's own body/footer, no portal) — the *same* two shapes as `Dialog`
> above (yes/no confirm, or a short form with one or two fields), but
> triggered from *inside* an already-open `QuickDetailDrawer`/
> `MoreDetailDrawer`. **Never a nested `Dialog` for this case** — see §1.7's
> own correction: a centered `Dialog` opened while a `vaul` drawer is open
> never becomes visible, a real bug in this exact library combination, not a
> style preference. The caller swaps the drawer's body (and its `footer`
> prop, since `InlineConfirm` supplies its own Cancel/Confirm row) rather
> than layering a second overlay on top.
>
> **Quick details** (narrow `vaul` drawer, `direction="right"` desktop /
> `"bottom"` mobile, `max-w-420px`–`480px`) — a peek at one row's state without
> leaving the list: a summary of the record's own fields already visible or one
> fetch away, 1–2 actions, closes back to exactly where the list was scrolled to.
> Background stays legible (light or no dim). No route ownership — refresh loses
> it, and that's fine, because reopening it is one click on the same row. §1.4.
>
> **More details** (wide `vaul` drawer, `direction="right"` desktop / `"bottom"`
> mobile at near-full height, `max-w-640px`–`720px`) — the full record: every
> field, an edit form, destructive actions, nested history if it's short. Dims the
> background (this is modal-weight, just not centered). Owns a shallow route
> (`?panel=<recordId>`) so it survives refresh and is linkable/shareable. §1.5.
>
> **Page** — the record has enough of its own internal structure (its own
> timeline, its own tabs, its own large data tables) that even a wide drawer would
> cramp it, or it is the console's primary destination for that entity, not a
> detail of something else. Message detail is the one existing example (§1.4,
> D15). The test: *if closing it should feel like leaving a page, it's a page; if
> closing it should feel like dismissing a panel, it's a drawer.*

Concretely, per screen (§4's groups):
- **Quick details**: a Providers/Routes/Sender IDs/Jobs/Opt-outs table row →
  narrow drawer with the row's own fields + a "View full details" link that
  upgrades to the wide drawer.
- **More details**: Provider edit, Route edit, Sender ID registration
  review/approve-reject, Webhook endpoint edit + secret reveal/rotate — the
  existing `providers-screen.tsx` edit `Dialog` (§1.7's territory is
  confirmations, not multi-field edit forms) becomes a **more-details drawer**,
  matching D14/D18's reasoning; secret rotation's own confirmation step inside
  that flow is an **inline confirmation** (see the rule above), not a nested
  `Dialog` — corrected from this document's original text, which specified a
  nested `Dialog` here without having checked it against the actual
  primitives; see §1.7's own correction note for what was found and fixed.
- **Page**: Messages list + Message detail (existing), Dashboard, Simulator,
  Audit log (a page-scale table, not a record of something else), Settings.

On mobile (<768px), both drawer weights render `direction="bottom"`, height
capped at roughly 90vh with a drag handle — "quick" stays visually shorter
(content-sized, not full height) while "more" opens closer to full height,
preserving the same weight distinction the desktop side-drawer widths express.

---

## 4. Information architecture

18 routes are not 18 flat sidebar rows. Grouped per §1.1's three-tier composition:

```text
[ Dashboard ]                                    ← flat, ungrouped, always first

MESSAGING
  Composer            (/)
  Messages            (/messages)
  Simulator           (/simulator)

DELIVERY
  Providers           (/providers)
  Routes               (/routes)
  Sender IDs           (/sender-ids)
  Webhooks             (/webhooks)

OPERATIONS
  Jobs                 (/jobs)
  Workers               (/workers)
  Opt-outs              (/opt-outs)
  Delivery lookup       (/delivery-lookup)

ADMIN
  Apps                  (/apps)
  Users & roles         (/users)
  Audit log             (/audit-log)
  Settings              (/settings)

──────────────────────────────────────           ← hairline, footer zone (LottieFiles §1.1)
  Component gallery     (/gallery)  — dev-only, de-emphasized like "Invite members"
  Signed in as <email> · Sign out
```

`/login` is not a nav item (pre-auth gate, no shell). `/api/*` is not a page.

Rationale for the four group names: they follow the operator's own mental model,
not the schema — "MESSAGING" is what you touch to send and watch traffic;
"DELIVERY" is the infrastructure that decides how a message leaves (this is where
grey-route detection, failover, and the routing simulator's siblings live
conceptually, even though Simulator itself sits under Messaging because it's a
read-only "what would happen" tool, not delivery configuration); "OPERATIONS" is
the worker/job/opt-out machinery that keeps the system healthy; "ADMIN" is
account/access/compliance surface. Four groups matches LottieFiles' own count
(workspace/projects/collections/footer) closely enough to trust the density.

**Off-canvas, <1024px (D7) — phone and tablet alike:** the same four groups
render as DaisyUI-native accordions inside the off-canvas panel — only the
group containing the current route starts expanded; the other three start
collapsed, so a phone user sees roughly 6–8 tappable rows on open, not 18.
Tapping a group header toggles it (no animation budget spent beyond DaisyUI's
own collapse transition); tapping a route closes the off-canvas panel and
navigates. The footer zone (gallery + account) stays pinned below the
accordion list, matching desktop.

**Icon-only rail, 1024–1279px:** sidebar renders with labels hidden, tooltips
via D5's DaisyUI `.tooltip` on hover/focus, matching the Linear-derived
density note in §1.3 — full labels return at ≥1280px. **Corrected during
Phase 0 (D12):** this is a plain `lg:`/`xl:` Tailwind responsive-class
switch, not a `usehooks` `useMediaQuery` read — see D12's own updated entry
for why a JS breakpoint read was tried first and found to break SSR.

**Correction, found landing Phase 0:** the two paragraphs above used to say
"Mobile (<768px)" / "Tablet (768–1024px)", which contradicts §6.1's own
breakpoint table below (off-canvas through `md`, i.e. through 1023px; the
icon rail is `lg`, 1024–1279px) — §6.1 is the later, more carefully reasoned
version (it states its own reason: "a 768px-wide iPad-mini-class viewport is
still too narrow for a persistent rail"), and is the one this build actually
implements. The numbers above are corrected to match it rather than treated
as two independently-true breakpoint schemes.

---

## 5. Component inventory

This section is on its own page: [components and layout](console-redesign-components-and-layout.md#5-component-inventory).

## 6. Layout system

This section is on its own page: [components and layout](console-redesign-components-and-layout.md#6-layout-system).

## 7. Build order

This section is on its own page: [build order and risks](console-redesign-build-order-and-risks.md#7-build-order).

## 8. Risks

This section is on its own page: [build order and risks](console-redesign-build-order-and-risks.md#8-risks).


# Console redesign: components and layout

This page is sections 5 and 6 of the [console redesign](console-redesign.md).

## 5. Component inventory

Verdict legend: **Port** = same component, Headless UI/DaisyUI internals, same
public API. **Refresh** = same component, no Radix dependency to remove, gets the
CVA/radius/DaisyUI-class pass. **Rebuild** = public API or mechanism changes.
**Delete** = removed outright.

| Component                        | Current basis                                                | Verdict                         | Target                                                                                                                                                                                                                                                                                                                                                                                                                |
| -------------------------------- | ------------------------------------------------------------ | ------------------------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `primitives/button.tsx`          | Radix `Slot` (asChild) + hand `Record` variants              | Rebuild                         | `cva()` variants; `Slot`/`asChild` removed, `buttonVariants` exported standalone (D4, D11)                                                                                                                                                                                                                                                                                                                            |
| `primitives/dialog.tsx`          | Radix `Dialog`                                               | Port                            | Headless UI `Dialog`/`DialogPanel`/`DialogTitle`/`DialogBackdrop`                                                                                                                                                                                                                                                                                                                                                     |
| `primitives/drawer.tsx`          | `vaul`                                                       | Refresh                         | `vaul`, unchanged dependency; gains `QuickDetailDrawer`/`MoreDetailDrawer` wrapper variants (§3, D14) — direction/width/dim baked in per variant so call sites can't accidentally blur the two                                                                                                                                                                                                                        |
| `primitives/dropdown-menu.tsx`   | Radix `DropdownMenu`                                         | Port                            | Headless UI `Menu`/`MenuButton`/`MenuItems`/`MenuItem`                                                                                                                                                                                                                                                                                                                                                                |
| `primitives/label.tsx`           | Radix `Label`                                                | Port                            | Headless UI `Field`/`Label` (v2's Field composition)                                                                                                                                                                                                                                                                                                                                                                  |
| `primitives/popover.tsx`         | Radix `Popover`                                              | Port                            | Headless UI `Popover`/`PopoverButton`/`PopoverPanel`                                                                                                                                                                                                                                                                                                                                                                  |
| `primitives/select.tsx`          | Radix `Select`                                               | Rebuild                         | Headless UI `Listbox`/`ListboxButton`/`ListboxOptions`/`ListboxOption` (D17) — API shape differs enough from Radix Select to need call-site review, not just an import swap                                                                                                                                                                                                                                           |
| `primitives/separator.tsx`       | Radix `Separator`                                            | Delete → replace                | 3-line plain `<div role="separator">`, no package (D6)                                                                                                                                                                                                                                                                                                                                                                |
| `primitives/tabs.tsx`            | Radix `Tabs`                                                 | Rebuild                         | Headless UI `TabGroup` behind a value-based `ValueTabs` adapter (D18)                                                                                                                                                                                                                                                                                                                                                 |
| `primitives/tooltip.tsx`         | Radix `Tooltip`                                              | Delete → replace                | DaisyUI `.tooltip`/`data-tip` (D5)                                                                                                                                                                                                                                                                                                                                                                                    |
| `primitives/command-menu.tsx`    | `cmdk` (standalone)                                          | Port, unchanged                 | `cmdk` (D17)                                                                                                                                                                                                                                                                                                                                                                                                          |
| `primitives/badge.tsx`           | Hand Tailwind + DaisyUI `badge` class                        | Refresh                         | `cva()` variants, new radius scale                                                                                                                                                                                                                                                                                                                                                                                    |
| `primitives/card.tsx`            | Hand Tailwind + DaisyUI `card` class (shadow opted out)      | Refresh                         | Same shape, new radius (`--radius-box`)                                                                                                                                                                                                                                                                                                                                                                               |
| `primitives/input.tsx`           | DaisyUI `input input-bordered`                               | Refresh                         | Same, new radius via `--radius-field`                                                                                                                                                                                                                                                                                                                                                                                 |
| `primitives/textarea.tsx`        | DaisyUI `textarea textarea-bordered`                         | Refresh                         | Same, new radius                                                                                                                                                                                                                                                                                                                                                                                                      |
| `primitives/table.tsx`           | Hand Tailwind, zero DaisyUI classes                          | Rebuild                         | DaisyUI `table`/`table-pin-rows` underneath existing bespoke row/cell logic (D16)                                                                                                                                                                                                                                                                                                                                     |
| `primitives/skeleton.tsx`        | Hand Tailwind                                                | Refresh                         | Unchanged behavior (static, no shimmer — a house rule, not negotiable), new radius token                                                                                                                                                                                                                                                                                                                              |
| `primitives/toast.tsx`           | Hand-rolled store, no Radix                                  | Refresh                         | Unchanged mechanism; class pass for radius/tokens only                                                                                                                                                                                                                                                                                                                                                                |
| `primitives/theme-toggle.tsx`    | Hand `useState` + `data-theme` flip                          | **Delete**                      | No replacement (constraint 2, D9)                                                                                                                                                                                                                                                                                                                                                                                     |
| `data/id-display.tsx`            | Hand, no Radix                                               | Refresh                         | Class pass only                                                                                                                                                                                                                                                                                                                                                                                                       |
| `data/msisdn-display.tsx`        | Hand, no Radix                                               | Refresh                         | Class pass only                                                                                                                                                                                                                                                                                                                                                                                                       |
| `data/timestamp-display.tsx`     | Hand, shared-tick external store                             | Refresh (mechanism kept, D13)   | Class pass only — the shared timer is domain logic, not chrome                                                                                                                                                                                                                                                                                                                                                        |
| `bespoke/state-timeline.tsx`     | Hand, composes `StateMark`/`PayloadInspector`/`Skeleton`     | Refresh                         | Class pass; drop `locale` prop (D10)                                                                                                                                                                                                                                                                                                                                                                                  |
| `bespoke/payload-inspector.tsx`  | Native `<details>` + `Tabs`                                  | Refresh + inherits Tabs rebuild | Class pass; `Tabs` import swaps to `ValueTabs`                                                                                                                                                                                                                                                                                                                                                                        |
| `bespoke/encoding-preview.tsx`   | Hand, composes `Textarea`/`Button`                           | Refresh                         | Class pass only — this is pure domain UI (GSM-7/UCS-2 preview), not chrome; keep as-is behaviorally                                                                                                                                                                                                                                                                                                                   |
| `bespoke/live-row.tsx`           | Hand, composes `TableRow`, `matchMedia` reduced-motion check | Refresh (mechanism kept)        | Reduced-motion check **stays exactly as written** — it is already SSR-safe and there is no library to migrate it to (D12); wash behavior, timing, and the "in-place, never reflow" contract are unchanged — this encodes a real correctness property (§6.5 rule 3 in the existing design doc lineage), not chrome                                                                                                     |
| `bespoke/inline-empty-state.tsx` | Hand, no dependency                                          | Refresh                         | Class pass only — the "inline, not a placard" rule is confirmed correct by research (§1.6), not revisited                                                                                                                                                                                                                                                                                                             |
| `status/status-tokens.ts`        | Pure data + `locale` prop plumbing                           | Rebuild (narrow)                | `MessageState`/`JobState`/`AttemptState` tables, hues, and glyph choices are **completely unchanged** — this is the one file the redesign must not touch semantically. The `locale`-prop plumbing is removed from the *components* that read this file, and `labelFr`/`tooltipFr` are deleted from the tables themselves (D10) — English `label`/`tooltip`, hues, families, glyphs and attention levels are untouched |
| `status/state-mark.tsx`          | Pure SVG, no dependency                                      | Port, unchanged                 | Zero changes — the eleven-glyph geometry is a correctness artifact (§7)                                                                                                                                                                                                                                                                                                                                               |
| `status/status-pill.tsx`         | Hand, composes `StateMark`                                   | Refresh                         | Class pass + drop `locale` prop; hue/attention logic unchanged                                                                                                                                                                                                                                                                                                                                                        |
| `status/job-status-pill.tsx`     | Hand                                                         | Refresh                         | Same treatment as `status-pill.tsx`                                                                                                                                                                                                                                                                                                                                                                                   |
| `status/attempt-status-pill.tsx` | Hand                                                         | Refresh                         | Same treatment as `status-pill.tsx`                                                                                                                                                                                                                                                                                                                                                                                   |

Package consequence: `@radix-ui/react-dialog`, `-dropdown-menu`, `-label`,
`-popover`, `-select`, `-tabs` are replaced by `@headlessui/react`.
`@radix-ui/react-separator`, `-slot`, `-tooltip` are removed with no replacement
package. `cva` is added; `@uidotdev/usehooks` is **not** (D12). `clsx`, `tailwind-merge`,
`cmdk`, `vaul`, `lucide-react` are unchanged.

---

## 6. Layout system

### 6.1 Breakpoints (mobile-first — base styles target the smallest viewport)

| Token | Width     | Sidebar behavior                                                                                                                                                   |
| ----- | --------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| base  | `<768px`  | Off-canvas, hidden by default, hamburger in a slim sticky top bar                                                                                                  |
| `md`  | `≥768px`  | Off-canvas still (tablet keeps the hamburger — a 768px-wide iPad-mini-class viewport is still too narrow for a persistent rail per Linear's own density cue, §1.3) |
| `lg`  | `≥1024px` | Persistent icon-only rail (labels hidden, `.tooltip` on hover)                                                                                                     |
| `xl`  | `≥1280px` | Persistent full sidebar with labels (LottieFiles' own ~240–260px width)                                                                                            |

Main container content max-width stays `1400px` (existing `messages-screen.tsx`
convention, kept — it already reads correctly against the reference density).

### 6.2 App shell sketch

Illustrative only — locks the composition, not final class names. `ConsoleShell`
wraps every authenticated route; `frontends/apps/admin/app/layout.tsx` renders it once.

```tsx
// frontends/apps/admin/app/console-shell.tsx (new; replaces console-nav.tsx's per-screen
// header pattern — see §7, "must survive untouched" for what this must NOT
// change about data fetching)
"use client";

import { NAV_GROUPS } from "./nav-groups"; // §4's structure, as data
import { SideNav } from "@vaam-apps/ui"; // DaisyUI .drawer-driven, D7

export function ConsoleShell({ children }: { children: React.ReactNode }) {
  return (
    <div className="drawer lg:drawer-open">
      <input id="console-nav" type="checkbox" className="drawer-toggle" />

      <div className="drawer-content flex min-h-dvh flex-col">
        {/* Slim sticky top bar — visible at every breakpoint; carries the
            hamburger below `lg`, search always, account control always. */}
        <header className="sticky top-0 z-30 flex h-14 items-center gap-3 border-edge border-b bg-base-200 px-4">
          <label htmlFor="console-nav" className="btn btn-square btn-ghost lg:hidden" aria-label="Open navigation">
            {/* hamburger icon */}
          </label>
          <span className="font-mono text-caption text-subtle-foreground">vsms</span>
          {/* search, account control */}
        </header>

        <main className="flex-1 px-4 py-6 lg:px-8 lg:py-10">{children}</main>
      </div>

      <div className="drawer-side z-40">
        <label htmlFor="console-nav" className="drawer-overlay" />
        <SideNav groups={NAV_GROUPS} className="min-h-dvh w-[260px] lg:w-[64px] xl:w-[260px]" />
      </div>
    </div>
  );
}
```

`SideNav` itself owns the collapsible-group-on-mobile behavior (Headless UI
`Disclosure`, §4) and the icon-only-rail-at-`lg` behavior (**corrected
during Phase 0**: plain `lg:`/`xl:` Tailwind responsive classes, not
`usehooks`' `useMediaQuery` — D12) — kept out of `ConsoleShell` so the shell
stays a pure layout container, matching constraint 3's "main container
holds the business logic" (i.e., the shell holds none).

### 6.3 One CVA variant sketch — `buttonVariants`

Locks the exact shape D4/D11 describe: a standalone exported variant function,
`Button` built on top of it, no `asChild`.

```tsx
// frontends/packages/ui/src/components/primitives/button.tsx
import { cva, type VariantProps } from "class-variance-authority";
import type { ButtonHTMLAttributes } from "react";
import { forwardRef } from "react";
import { cn } from "../../lib/cn";

export const buttonVariants = cva("btn font-sans font-semibold rounded-field", {
  variants: {
    variant: {
      primary: "btn-primary",
      secondary: "btn-outline",
      ghost: "btn-ghost",
      destructive: "btn-error",
    },
    size: {
      sm: "btn-sm",
      md: "",
      icon: "btn-square btn-sm",
    },
  },
  defaultVariants: { variant: "primary", size: "md" },
});

export interface ButtonProps
  extends ButtonHTMLAttributes<HTMLButtonElement>,
    VariantProps<typeof buttonVariants> {}

export const Button = forwardRef<HTMLButtonElement, ButtonProps>(
  ({ className, variant, size, ...props }, ref) => (
    <button ref={ref} className={cn(buttonVariants({ variant, size }), className)} {...props} />
  ),
);
Button.displayName = "Button";

// A link that must look like a button no longer needs `asChild` + `Slot`:
// <a href="/messages" className={buttonVariants({ variant: "secondary", size: "sm" })}>View</a>
```

### 6.4 One `vaul` drawer sketch — the quick-vs-more distinction, encoded

Locks D14 as code, not just prose — direction, width, and dimming are baked into
two named exports so a call site cannot produce a drawer that's ambiguously
in-between.

**Flagged for whoever builds Bucket C (Phase 1), not fixed here — out of
Phase 0's own scope, but the mechanism is now known and worth checking
before this sketch is trusted verbatim.** The `useMediaQuery` call below has
the identical shape that broke `SideNav`'s SSR pass during Phase 0 (D12's
own updated entry has the full finding: `@uidotdev/usehooks`' `useMediaQuery`
hard-`throw`s in `getServerSnapshot`). A drawer's content usually never
renders during SSR — it's normally gated behind an `open` state that starts
`false` — but D14's own "more details" drawer is explicitly deep-linkable
(`?panel=<recordId>`, so it "survives refresh"), which means a page *can*
load with `open` already `true` on the very first server render. Whoever
implements this sketch for real should either confirm that path never
actually reaches this component during SSR, or apply the same fix `side-nav.tsx`
now uses (CSS-driven, not a JS breakpoint read) rather than assuming the
sketch's own `useMediaQuery` call is safe as written.

```tsx
// frontends/packages/ui/src/components/primitives/drawer.tsx
"use client";

import { Drawer as DrawerPrimitive } from "vaul";
import { cn } from "../../lib/cn";

export const Drawer = DrawerPrimitive.Root;
export const DrawerTrigger = DrawerPrimitive.Trigger;
export const DrawerClose = DrawerPrimitive.Close;

/** Quick details (§3): narrow, background stays legible, no route ownership.
 * Caller owns open/onOpenChange; caller does NOT own direction or width. */
export function QuickDetailContent({
  children,
  className,
}: {
  children: React.ReactNode;
  className?: string;
}) {
  // Bottom sheet on a phone, right-hand panel from `md` up — expressed as
  // responsive classes, never a `useMediaQuery` read (D12). Both variants
  // are in the markup and CSS picks one, so this server-renders correctly
  // and there is no client-only boundary to pay for.
  return (
    <DrawerPrimitive.Portal>
      {/* deliberately no <DrawerPrimitive.Overlay> — background stays legible */}
      <DrawerPrimitive.Content
        className={cn(
          "fixed z-50 flex flex-col bg-surface-2 shadow-[var(--shadow-dialog)]",
          // phone: bottom sheet
          "inset-x-0 bottom-0 max-h-[70vh] rounded-t-box border-edge border-t",
          // md+: right-hand panel — reset the sheet-only properties explicitly
          "md:inset-x-auto md:inset-y-0 md:right-0 md:h-full md:max-h-none md:w-full md:max-w-[440px]",
          "md:rounded-t-none md:border-t-0 md:border-edge md:border-l",
          className,
        )}
      >
        {children}
      </DrawerPrimitive.Content>
    </DrawerPrimitive.Portal>
  );
}

/** More details (§3): wide, dims the background, expected to carry a
 * shallow route (`?panel=<id>`) at the call site — this component doesn't
 * own routing, only the visual weight that signals "this is a
 * destination." */
export function MoreDetailContent({
  children,
  className,
}: {
  children: React.ReactNode;
  className?: string;
}) {
  const isMobile = useMediaQuery("(max-width: 767px)");
  return (
    <DrawerPrimitive.Portal>
      <DrawerPrimitive.Overlay className="fixed inset-0 z-50 bg-black/60" />
      <DrawerPrimitive.Content
        className={cn(
          isMobile
            ? "fixed inset-x-0 bottom-0 z-50 max-h-[92vh] rounded-t-box border-edge border-t"
            : "fixed inset-y-0 right-0 z-50 h-full w-full max-w-[680px] border-edge border-l",
          "flex flex-col bg-surface-2 shadow-[var(--shadow-dialog)]",
          className,
        )}
      >
        {children}
      </DrawerPrimitive.Content>
    </DrawerPrimitive.Portal>
  );
}
```

---

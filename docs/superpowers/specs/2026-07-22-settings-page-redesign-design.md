# Settings Page Redesign — Design

Date: 2026-07-22
Status: Approved

## Problem

The settings window (`settings.html`, 720×560, resizable, min 560×420) stacks
three unrelated panels — `AuthPanel`, `CustomizationPanel`,
`WindowBehaviorPanel` — in a single vertical scroll that already overflows
well past the window's default height. Visual language is inconsistent:

- `CustomizationPanel` is wrapped in its own card (`#131318` background,
  rounded); `AuthPanel` and `WindowBehaviorPanel` float directly on the page
  background with no card treatment.
- `CustomizationPanel` has custom-styled pill toggles; `WindowBehaviorPanel`'s
  five checkboxes (lock, click-through, resizable, hide-on-pause, launch-with-
  Spotify) are unstyled native OS checkboxes.
- Two accent colors compete for the same "selected/active" meaning: violet
  (`#a855f7`, active preset/cover/theme cards) and Spotify green (`#1db954`,
  toggle switches + connect button).
- The preset thumbnails in `LayoutThumbnail.svelte` are hand-drawn
  abstractions that have already drifted from the real widget presets fixed
  earlier this session (no accent bar on the Discord thumbnail at all; the
  Minimal thumbnail's circle has left padding that contradicts the flush
  nesting the real widget now uses; Compact/Boxy/macOS thumbnails don't
  reflect the stretch/center alignment fixes).

## Design

### Navigation: sidebar with sections

Replace the single-scroll page with a persistent left sidebar (three items —
Compte, Apparence, Comportement) and a scrollable content pane on the right
showing only the active section. Each section fits comfortably within the
560px-tall window without the multi-thousand-pixel scroll the current page
has.

- New top-level component `src/settings/SettingsShell.svelte`: owns the
  active-section `$state`, renders the sidebar nav + active panel.
- `AuthPanel`, `CustomizationPanel`, `WindowBehaviorPanel` keep their
  existing internals/stores/services untouched — they're mounted one at a
  time inside the content pane, unchanged except for restyled markup (cards,
  toggles) to match the new visual language.
- `src/settings/App.svelte` shrinks to just mounting `SettingsShell`.

### Visual language: single accent, unified cards

- **Violet (`#a855f7`) becomes the one accent** for every "active/selected/on"
  state: preset cards, cover-shape cards, theme cards, the sidebar's active
  nav item, and all toggle switches (replacing green on
  `CustomizationPanel`'s toggles and adding style to `WindowBehaviorPanel`'s).
- **Green (`#1db954`) is reserved for exactly one place**: the "Se connecter
  avec Spotify" button in `AuthPanel`, as the one deliberate nod to Spotify
  branding. The secondary/link buttons in `AuthPanel` stay neutral.
- Every panel's content sits on the same card treatment (`#17171d`/`#131318`
  panel background, `#26262e` borders, consistent border-radius/padding)
  instead of `CustomizationPanel` alone having a card.
- A single shared toggle-switch style (pill track + circular thumb, violet
  when on) replaces both the ad hoc CSS in `CustomizationPanel` and the bare
  `<input type="checkbox">`s in `WindowBehaviorPanel`. Implemented once,
  reused by both panels (extracted into a small shared component or a
  shared CSS class — implementation detail for the plan, not a new visual
  design).

### Preset thumbnails: retouch in place, don't re-architect

Per explicit direction: keep `LayoutThumbnail.svelte`'s existing abstract
building blocks (`row`/`col`/`pill`/`window`/`art`/`lines`/`line`/`box`), not
a live miniaturized render of the real layout components. Fix the specific
places where the abstraction now lies about the real preset, mirroring the
same fixes already applied to the real widget this session:

- **Minimal**: the pill's cover circle sits flush against the pill's left
  end (0 inset) instead of the current 3px left padding — same
  concentric-nesting fix as `MinimalLayout.svelte`.
- **Discord**: add the accent bar (currently entirely missing from the
  thumbnail), spanning the height of the cover+text row only — not the
  wordmark row above it — matching `DiscordLayout.svelte`'s `.active-indicator`
  fix.
- **Compact / Boxy / macOS**: the cover and text block stretch/center on the
  same cross-axis instead of the cover being top-anchored while text is
  taller, matching each real layout's alignment fix.
- Gallery/Shell thumbnails are already representative; no change needed
  beyond restyling the surrounding card.

The approved mockup (`.superpowers/brainstorm/1487-1784748223/content/settings-redesign-v2.html`)
is the reference for the resulting proportions.

### Out of scope

- No change to any store/service/Tauri command — this is a presentation-only
  reshuffle of existing panels plus a thumbnail visual fix.
- No live-rendered preset previews (explicitly rejected in favor of
  retouching the existing abstractions).
- No new settings/behavior — `AuthPanel` and `WindowBehaviorPanel`'s actual
  functionality is unchanged, only their markup/styling and which section
  they render under.
- No changes to the widget itself (already covered by the two commits
  earlier this session) or to `settings.html`'s window size/constraints.

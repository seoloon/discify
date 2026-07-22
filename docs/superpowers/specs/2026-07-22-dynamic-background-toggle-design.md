# Dynamic Colors — Background Scope Toggle — Design

Date: 2026-07-22
Status: Approved

## Problem

"Couleurs dynamiques" (`magic_colors`) currently paints the *entire* widget
background with the album art's dominant color (`palette.dominant` in
`applyAppearance.ts`). Some album covers yield a very light/bright dominant
color, which makes the whole widget background bright and hurts readability
("explode les yeux"). The user wants the ability to keep dynamic colors for
accents only, without disabling dynamic colors altogether.

## Design

Add a new boolean setting, `dynamic_background`, that scopes where the
extracted palette is applied:

- **On (default, current behavior):** background uses `palette.dominant`,
  text contrast follows `palette.is_dark`, accent uses `palette.accent`.
- **Off:** background and text fall back to the static theme
  (`theme_mode`: dark/light), exactly as when `magic_colors` is off. The
  accent (progress bar, glow, buttons) still uses `palette.accent` — only the
  background/text are exempted.

This setting is only meaningful (and only shown in the UI) while
`magic_colors` is on; it has no effect otherwise.

### Data flow

- `AppearanceSettings` (both `src/types/appearance.ts` and
  `src-tauri/src/storage/settings.rs`) gains `dynamic_background: bool`,
  defaulting to `true`.
- New Tauri command `set_dynamic_background`, mirroring the existing
  `set_magic_colors` plumbing exactly (`appearance.rs` → `commands.rs` →
  `lib.rs` registration → `appearanceService.ts` → `appearanceStore.svelte.ts`).
- `applyAppearance.ts`: split the single `useDynamic` flag into two:
  - `useDynamicAccent = appearance.magic_colors && palette !== null` (unchanged
    gate, drives `accent` and the glow shadow).
  - `useDynamicBg = useDynamicAccent && appearance.dynamic_background` (drives
    `bgHex` and the `is_dark`/text-contrast source: `palette.is_dark` when on,
    `dark` (theme_mode) when off).

### UI

In `CustomizationPanel.svelte`, under the existing "Couleurs dynamiques"
toggle-row, add a second toggle-row, shown only when `magic_colors` is
checked:

- Title: "Colorer tout le fond"
- Description: "Désactive pour garder un fond neutre et n'appliquer la
  couleur dynamique qu'à l'accent."

Same `toggle-row` markup/style as `cover_glow`/`cover_blur`, so no new CSS.

## Out of scope

- No intensity slider / partial blending — this is a binary toggle per the
  user's explicit ask.
- No change to how the palette itself is extracted or cached.

# Locked-Ratio Corner Resize — Design

Date: 2026-07-22
Status: Approved

## Problem

The widget window is currently `resizable: true` in `tauri.conf.json`, which
hands resizing entirely to the OS: the user can drag any edge or corner,
independently stretching width or height. Since every layout preset
(`layouts.ts`) is hand-tuned to a specific aspect ratio (album art size,
panel proportions, text sizing), an independent-axis resize distorts the
preset and breaks its look. The user wants to be able to scale the widget
up/down, but only uniformly, and only via the corners — never by
independently dragging a single edge.

## Design

### Disable native resize, replace with custom corner handles

`tauri.conf.json`'s widget window becomes permanently non-resizable at the
OS level (`resizable: false`). The existing `set_widget_resizable` /
`set_resizable` plumbing (`window/widget.rs`, `windowStore.svelte.ts`,
`WindowBehaviorPanel.svelte`'s "Autoriser le redimensionnement" toggle) is
repurposed: instead of toggling the OS's native resize, it now
enables/disables our own corner-drag handles. The stored setting name and
UI label stay the same — only what they control changes.

Four invisible ~14px hit regions are added to `App.svelte`'s widget root, one
per corner, each showing the matching diagonal resize cursor
(`nwse-resize` for top-left/bottom-right, `nesw-resize` for
top-right/bottom-left) on hover. They're inert (not rendered/interactive)
when `windowStore.resizable` is false or the widget is locked
(`windowStore.locked`) — same gating the existing move-drag already uses.

### Resize mechanics

Pointer-based, following the same pattern as the existing custom
move-drag (pointer capture, `screenX/screenY` deltas scaled by
`devicePixelRatio`, direct Tauri `setPosition`/`setSize` calls — no native
drag APIs):

1. On `pointerdown` on a corner handle: capture the pointer, record the
   window's current `outerPosition()` and `outerSize()`, and identify the
   **anchor corner** (the opposite corner, which must stay visually fixed)
   from which handle was grabbed.
2. On `pointermove`: compute the pointer's offset from the anchor corner,
   and derive a uniform scale factor from the diagonal distance:
   `scale = hypot(offsetX, offsetY) / hypot(width0, height0)`, clamped to
   `[0.75, 1.75]`. New size = `(baseWidth * scale, baseHeight * scale)`
   where `baseWidth/baseHeight` is the *active layout's* unscaled
   `windowSize` (`layouts.ts`) — not the pre-drag size — so repeated resizes
   don't compound rounding error.
3. Reposition so the anchor corner stays fixed: e.g. dragging the
   bottom-right handle keeps position unchanged (size grows down/right);
   dragging the top-left handle shifts `x`/`y` up/left by the size delta so
   the bottom-right corner doesn't move. Same logic mirrored for the other
   two corners.
4. On `pointerup`: release capture, persist the resulting scale factor.

`setWidgetSize`/`window::widget::set_size` (already exists) is reused for
the live size updates; a new Tauri command persists the scale.

### Persistence

A single global `size_scale: f64` (default `1.0`) is added to
`WindowSettings`, clamped to `[0.75, 1.75]` on write. On layout switch and
on app startup, the effective window size is `layout.windowSize * size_scale`
instead of `layout.windowSize` verbatim — so the chosen scale survives
layout switches and restarts, per the user's explicit ask ("lock the
preset's ratio", not "remember a size per preset").

### Out of scope

- No per-layout scale memory (explicitly declined in favor of simplicity).
- No visible resize-handle affordance (grip icons/lines) — invisible hit
  regions with cursor feedback only, consistent with the widget's existing
  "whole surface is a drag handle" philosophy.
- No changes to `minWidth`/`minHeight` window constraints already in
  `tauri.conf.json` — the `[0.75, 1.75]` scale clamp is the only bound.

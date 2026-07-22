# Settings Page Redesign Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the settings window's single long scroll with a sidebar-navigated layout, unify the visual language on one violet accent with styled toggle switches everywhere, and retouch the preset thumbnails so they stop lying about how the real widget presets look.

**Architecture:** A new `SettingsShell.svelte` owns sidebar navigation and mounts one existing panel (`AuthPanel` / `CustomizationPanel` / `WindowBehaviorPanel`) at a time in a content pane — their stores/services are untouched, only their markup/styling changes. A new `ToggleSwitch.svelte` is the one shared, reusable violet pill-toggle used by both `CustomizationPanel` and `WindowBehaviorPanel`. `LayoutThumbnail.svelte` keeps its existing abstract building blocks, with targeted CSS fixes for Minimal/Discord/Compact/Boxy/macOS.

**Tech Stack:** Svelte 5 (runes), TypeScript, Vite. No new dependencies.

## Global Constraints

- Single accent color `#a855f7` (violet) for every active/selected/on state (cards, nav, toggles). `#1db954` (Spotify green) appears in exactly one place: the "Se connecter avec Spotify" button.
- No store/service/Tauri command changes — presentation-only.
- No live-rendered preset previews — thumbnails stay hand-drawn abstractions (per approved design spec `docs/superpowers/specs/2026-07-22-settings-page-redesign-design.md`).
- Settings window stays 720×560 default / 560×420 min (`src-tauri/tauri.conf.json`) — not part of this plan.
- Reference for thumbnail proportions and sidebar layout: the approved mockup `.superpowers/brainstorm/1487-1784748223/content/settings-redesign-v2.html`.

---

### Task 1: Shared `ToggleSwitch` component

**Files:**
- Create: `src/features/settings/ToggleSwitch.svelte`

**Interfaces:**
- Produces: `ToggleSwitch` Svelte component with props `{ checked: boolean; onchange: (checked: boolean) => void; title: string; desc?: string }`, rendering a full toggle row (title + optional description + the pill switch itself) — consumed by Tasks 4 and 5.

- [ ] **Step 1: Write the component**

```svelte
<script lang="ts">
  let { checked, onchange, title, desc }: {
    checked: boolean;
    onchange: (checked: boolean) => void;
    title: string;
    desc?: string;
  } = $props();
</script>

<label class="toggle-row">
  <span class="text">
    <span class="title">{title}</span>
    {#if desc}<span class="desc">{desc}</span>{/if}
  </span>
  <input
    type="checkbox"
    role="switch"
    aria-checked={checked}
    {checked}
    onchange={(e) => onchange((e.target as HTMLInputElement).checked)}
  />
</label>

<style>
  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.55rem 0;
    cursor: pointer;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .title {
    font-size: 0.85rem;
    color: #f2f2f5;
  }

  .desc {
    font-size: 0.72rem;
    color: #9a9aa5;
  }

  input[type="checkbox"] {
    appearance: none;
    width: 36px;
    height: 21px;
    border-radius: 999px;
    background: #2c2c34;
    position: relative;
    cursor: pointer;
    flex-shrink: 0;
    margin: 0;
    transition: background 0.15s ease;
  }

  input[type="checkbox"]::before {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 17px;
    height: 17px;
    border-radius: 50%;
    background: #cfcfd6;
    transition: transform 0.15s ease, background 0.15s ease;
  }

  input[type="checkbox"]:checked {
    background: #a855f7;
  }

  input[type="checkbox"]:checked::before {
    transform: translateX(15px);
    background: #fff;
  }
</style>
```

- [ ] **Step 2: Verify it type-checks**

Run: `npx tsc --noEmit`
Expected: no errors.

- [ ] **Step 3: Commit**

```bash
git add src/features/settings/ToggleSwitch.svelte
git commit -m "Add shared violet ToggleSwitch component for settings toggles"
```

---

### Task 2: Retouch `LayoutThumbnail.svelte` for fidelity

**Files:**
- Modify: `src/features/appearance/LayoutThumbnail.svelte`

**Interfaces:**
- Consumes: nothing new (same `layout: LayoutDefinition` prop).
- Produces: same component/markup contract used by `CustomizationPanel.svelte` — no signature change, CSS-only fix.

- [ ] **Step 1: Fix the Minimal pill's cover nesting**

In the `{:else if layout.id === "minimal"}` branch, the pill currently reads:

```svelte
<div class="pill">
  <span class="art tiny"></span>
  <span class="line short"></span>
</div>
```

Leave the markup as-is, but change the CSS so the cover is flush against the pill's left end instead of padded — mirroring `MinimalLayout.svelte`'s `padding: 0 14px 0 0` fix. Replace the `.pill` and `.art.tiny` rules:

```css
.pill {
  display: flex;
  align-items: stretch;
  gap: 4px;
  width: 100%;
  height: 100%;
  background: #34343e;
  border-radius: 999px;
  padding: 0 8px 0 0;
}

.art.tiny {
  aspect-ratio: 1;
  height: 100%;
  width: auto;
  border-radius: 50%;
}
```

(Remove the old `.art.tiny { width: 10px; height: 10px; border-radius: 50%; }` rule — this replaces it.) Also add `align-self: center;` to `.line.short` so the text line stays vertically centered against the now taller/shorter-varying pill: add to the existing `.line` rule block a new modifier:

```css
.pill .line {
  align-self: center;
}
```

- [ ] **Step 2: Add the missing Discord accent bar**

In the `{:else if layout.id === "discord"}` branch, change:

```svelte
{:else if layout.id === "discord"}
  <div class="window">
    <span class="wordmark">Di</span>
    <span class="row inset">
      <span class="art"></span>
      <span class="lines"><span class="line long"></span><span class="line short"></span></span>
    </span>
  </div>
```

to:

```svelte
{:else if layout.id === "discord"}
  <div class="window">
    <span class="wordmark">Di</span>
    <span class="row inset discord-body">
      <span class="accent-bar"></span>
      <span class="art"></span>
      <span class="lines"><span class="line long"></span><span class="line short"></span></span>
    </span>
  </div>
```

Add new CSS rules (the accent bar spans the height of this row only, not the wordmark above it — matching `DiscordLayout.svelte`'s `.active-indicator` fix):

```css
.discord-body {
  position: relative;
  align-items: stretch;
}

.accent-bar {
  width: 2px;
  align-self: stretch;
  background: #fff;
  border-radius: 1px;
  flex-shrink: 0;
}
```

- [ ] **Step 3: Stretch-align Compact, Boxy, and macOS covers against their text blocks**

For Compact (`{#if layout.id === "compact"}`) and macOS's inner content row (`<span class="row inset">` inside the `macos` branch), and Boxy's `.row`, the cover (`.art`) currently top-anchors while `.lines`/`.box` stack can be taller. Change the shared `.row` rule to stretch by default:

```css
.row {
  display: flex;
  align-items: stretch;
  gap: 4px;
  width: 100%;
}
```

(This replaces the existing `.row { display: flex; align-items: center; gap: 4px; width: 100%; }` — `align-items` changes from `center` to `stretch`.) Then make `.art` fill that stretched height instead of a fixed 14px:

```css
.art {
  aspect-ratio: 1;
  height: 100%;
  width: auto;
  border-radius: 3px;
  background: #6b6b78;
  flex-shrink: 0;
}

.art.big {
  /* same stretch behavior, kept as a distinct class for the Boxy branch's larger corner radius look */
  border-radius: 4px;
}
```

Remove the old fixed-size `.art { width: 14px; height: 14px; ... }` and `.art.big { width: 20px; height: 20px; }` rules — replaced by the two blocks above. Also add `justify-content: center;` to `.lines` so short single/double-line stacks stay centered against the now-taller row instead of top-packed:

```css
.lines {
  display: flex;
  flex-direction: column;
  justify-content: center;
  gap: 3px;
  flex: 1;
  min-width: 0;
}
```

- [ ] **Step 4: Verify it type-checks and builds**

Run: `npx tsc --noEmit && npx vite build`
Expected: no errors, build succeeds.

- [ ] **Step 5: Visual check**

Start `npx vite dev --port 1420 --strictPort` in the background, navigate to `http://localhost:1420/settings.html`, screenshot the preset grid at the top of "Personnalisation". Confirm: Minimal's circle now touches the pill's left edge with no gap, Discord shows a white bar to the left of its cover, and Compact/Boxy/macOS's cover fills the same height as their text lines instead of sitting shorter/top-anchored. Stop the dev server after.

- [ ] **Step 6: Commit**

```bash
git add src/features/appearance/LayoutThumbnail.svelte
git commit -m "Fix preset thumbnail fidelity: Minimal nesting, Discord accent bar, cover/text alignment"
```

---

### Task 3: Restyle `CustomizationPanel.svelte` onto the shared toggle and violet accent

**Files:**
- Modify: `src/features/appearance/CustomizationPanel.svelte`

**Interfaces:**
- Consumes: `ToggleSwitch` from Task 1 (`import ToggleSwitch from "../settings/ToggleSwitch.svelte"`).
- Produces: same external contract (still reads/writes `appearanceStore` exactly as before) — no change for other files that import this component.

- [ ] **Step 1: Import `ToggleSwitch` and replace the four raw toggle rows**

Add the import:

```ts
import ToggleSwitch from "../settings/ToggleSwitch.svelte";
```

Replace each of the four `<label class="toggle-row">...<input type="checkbox".../></label>` blocks with a `ToggleSwitch` call. For example, the cover-glow block becomes:

```svelte
<ToggleSwitch
  title="Glow de la pochette"
  desc="Ajoute une lueur autour de la pochette."
  checked={appearanceStore.settings.cover_glow}
  onchange={(v) => appearanceStore.setCoverGlow(v)}
/>
```

Apply the same substitution to cover-blur, magic-colors, and dynamic-background, keeping each one's existing title/desc text and store call unchanged (only the markup changes, from a raw `<label>`/`<input>` to `<ToggleSwitch .../>`).

- [ ] **Step 2: Remove the now-unused checkbox/toggle-row CSS**

Delete these rules from the `<style>` block (now dead — `ToggleSwitch` owns its own styling): `.toggle-row`, `.toggle-title`, `.toggle-desc`, and the whole `input[type="checkbox"]` / `input[type="checkbox"]::before` / `input[type="checkbox"]:checked` / `input[type="checkbox"]:checked::before` block.

- [ ] **Step 3: Flatten the outer `.customization` card**

`CustomizationPanel` is about to be mounted inside `SettingsShell`'s own content pane (Task 6), which already provides the section's visual separation via the sidebar — a second nested rounded card around the whole panel would double-box it, which the approved mockup doesn't show (its "Apparence" pane has section labels directly on the pane background, no boxed wrapper around the whole thing). Change:

```css
.customization {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
  background: #131318;
  border-radius: 14px;
  padding: 1.25rem 1.5rem 1.5rem;
  color: #f2f2f5;
}
```

to:

```css
.customization {
  display: flex;
  flex-direction: column;
  gap: 1.25rem;
  color: #f2f2f5;
}
```

Leave every other rule (`.block`, `.card`, `.card.active`, `.swatch`, etc.) untouched — those are the mockup's actual card/row-level chrome and stay exactly as they are.

- [ ] **Step 4: Verify it type-checks and builds**

Run: `npx tsc --noEmit && npx vite build`
Expected: no errors.

- [ ] **Step 5: Visual check**

Start the dev server, navigate to `settings.html`, screenshot the "Pochette" and "Couleurs" blocks. Confirm all four toggles now render as violet pill switches identical in style to `ToggleSwitch`, the "off" state still shows a neutral gray track, and the panel no longer sits inside its own dark rounded card (it's flat against the page/pane background, matching the mockup). Stop the dev server after.

- [ ] **Step 6: Commit**

```bash
git add src/features/appearance/CustomizationPanel.svelte
git commit -m "Switch CustomizationPanel onto the shared violet ToggleSwitch and drop its nested card"
```

---

### Task 4: Restyle `WindowBehaviorPanel.svelte` onto the shared toggle

**Files:**
- Modify: `src/features/widget/WindowBehaviorPanel.svelte`

**Interfaces:**
- Consumes: `ToggleSwitch` from Task 1 (`import ToggleSwitch from "../settings/ToggleSwitch.svelte"`).
- Produces: same external contract (still reads/writes `windowStore` exactly as before).

- [ ] **Step 1: Import `ToggleSwitch` and replace all five checkboxes**

Add the import:

```ts
import ToggleSwitch from "../settings/ToggleSwitch.svelte";
```

Replace the five `<label class="toggle-row"><input type="checkbox" .../> text</label>` blocks. For example, the lock toggle:

```svelte
<ToggleSwitch
  title="Verrouiller le widget"
  desc="Empêche de le déplacer accidentellement."
  checked={windowStore.locked}
  onchange={(v) => windowStore.setLocked(v)}
/>
```

Apply the same pattern to click-through, resizable, hide-on-pause, and launch-with-Spotify, splitting each existing single-line label text into a `title` (short) and `desc` (the parenthetical/explanatory part) to match `ToggleSwitch`'s two-line layout — e.g. click-through's current text "Click-through (les clics traversent le widget)" becomes `title="Click-through"` / `desc="Les clics traversent le widget."`.

For the delay slider (currently nested under `{#if windowStore.hideOnPause}`) and the click-through hint paragraph, leave the surrounding conditional/markup structure as-is — only the checkbox rows above them change.

- [ ] **Step 2: Remove the now-dead `.toggle-row` CSS**

Delete the `.toggle-row` rule from this component's `<style>` block (moved into `ToggleSwitch`).

- [ ] **Step 3: Verify it type-checks and builds**

Run: `npx tsc --noEmit && npx vite build`
Expected: no errors.

- [ ] **Step 4: Visual check**

Start the dev server, navigate to `settings.html`, scroll to "Comportement de la fenêtre", screenshot it. Confirm all five toggles are now violet pill switches (not native OS checkboxes), and toggling "Masquer automatiquement le widget en pause" still reveals the delay slider (unchanged conditional). Stop the dev server after.

- [ ] **Step 5: Commit**

```bash
git add src/features/widget/WindowBehaviorPanel.svelte
git commit -m "Switch WindowBehaviorPanel onto the shared violet ToggleSwitch"
```

---

### Task 5: Violet links on `AuthPanel.svelte`

**Files:**
- Modify: `src/features/auth/AuthPanel.svelte`

**Interfaces:**
- Consumes: nothing new.
- Produces: same external contract — no props/behavior change, styling only.

`AuthPanel` stays flat (no boxed card wrapper) once mounted inside `SettingsShell`'s content pane — same reasoning as Task 3 Step 3: the sidebar/pane already provides the section boundary, so `.panel`'s existing `display: flex; flex-direction: column; gap: 0.75rem;` (no background) is left as-is.

- [ ] **Step 1: Move `.link` off Spotify green onto the shared violet accent**

Per the design spec, green is reserved for the connect button only. Change:

```css
button.link {
  background: none;
  border: none;
  color: #1db954;
  text-decoration: underline;
  padding: 0;
  font: inherit;
}
```

to:

```css
button.link {
  background: none;
  border: none;
  color: #c084fc;
  text-decoration: underline;
  padding: 0;
  font: inherit;
}
```

(`#c084fc` is a lighter violet tuned for readability as underlined inline text on the dark pane background — the same hue family as `#a855f7`, not the flat accent used for borders/toggles.)

- [ ] **Step 2: Verify it type-checks and builds**

Run: `npx tsc --noEmit && npx vite build`
Expected: no errors.

- [ ] **Step 3: Visual check**

Start the dev server, navigate to `settings.html`, screenshot the "Compte Spotify" section. Confirm the "Spotify Developer Dashboard" and "Copier" links are now violet, and the "Se connecter avec Spotify" button is still green. Stop the dev server after.

- [ ] **Step 4: Commit**

```bash
git add src/features/auth/AuthPanel.svelte
git commit -m "Move AuthPanel's inline links off Spotify green onto the shared violet accent"
```

---

### Task 6: `SettingsShell` sidebar navigation

**Files:**
- Create: `src/features/settings/SettingsShell.svelte`
- Modify: `src/settings/App.svelte`

**Interfaces:**
- Consumes: `AuthPanel` (`../auth/AuthPanel.svelte`), `CustomizationPanel` (`../appearance/CustomizationPanel.svelte`), `WindowBehaviorPanel` (`../widget/WindowBehaviorPanel.svelte`) — mounted unchanged, each still handles its own `onMount`/store `init()` internally.
- Produces: `SettingsShell` Svelte component with no props, self-contained (owns its own `activeSection` state) — consumed only by `src/settings/App.svelte`.

- [ ] **Step 1: Write `SettingsShell.svelte`**

```svelte
<script lang="ts">
  import AuthPanel from "../auth/AuthPanel.svelte";
  import CustomizationPanel from "../appearance/CustomizationPanel.svelte";
  import WindowBehaviorPanel from "../widget/WindowBehaviorPanel.svelte";

  type Section = "account" | "appearance" | "behavior";

  const SECTIONS: { id: Section; label: string; icon: string }[] = [
    { id: "account", label: "Compte", icon: "🎧" },
    { id: "appearance", label: "Apparence", icon: "🎨" },
    { id: "behavior", label: "Comportement", icon: "🪟" },
  ];

  let active = $state<Section>("appearance");
</script>

<div class="shell">
  <nav class="sidebar">
    <span class="brand">Discify</span>
    {#each SECTIONS as section (section.id)}
      <button
        class="nav-item"
        class:active={active === section.id}
        onclick={() => (active = section.id)}
      >
        <span class="ico">{section.icon}</span>
        {section.label}
      </button>
    {/each}
  </nav>

  <div class="content">
    {#if active === "account"}
      <AuthPanel />
    {:else if active === "appearance"}
      <CustomizationPanel />
    {:else if active === "behavior"}
      <WindowBehaviorPanel />
    {/if}
  </div>
</div>

<style>
  .shell {
    display: flex;
    height: 100vh;
    box-sizing: border-box;
  }

  .sidebar {
    width: 190px;
    flex-shrink: 0;
    background: #131318;
    border-right: 1px solid #212128;
    padding: 18px 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    box-sizing: border-box;
  }

  .brand {
    font-size: 0.95rem;
    font-weight: 800;
    letter-spacing: -0.02em;
    padding: 0 8px 14px;
    color: #f2f2f5;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 10px;
    border-radius: 8px;
    font-size: 0.85rem;
    color: #b4b4bd;
    background: none;
    border: none;
    font: inherit;
    cursor: pointer;
    text-align: left;
  }

  .nav-item:hover {
    background: #1a1a20;
    color: #f2f2f5;
  }

  .nav-item.active {
    background: linear-gradient(135deg, rgba(168, 85, 247, 0.18), rgba(168, 85, 247, 0.06));
    color: #fff;
    box-shadow: inset 2px 0 0 #a855f7;
  }

  .ico {
    width: 18px;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0.85;
  }

  .content {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 22px 26px;
    box-sizing: border-box;
  }
</style>
```

- [ ] **Step 2: Shrink `App.svelte` to just mount the shell**

Replace the entire contents of `src/settings/App.svelte` with:

```svelte
<script lang="ts">
  import SettingsShell from "../features/settings/SettingsShell.svelte";
</script>

<SettingsShell />

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    font-family: system-ui, sans-serif;
    background: #0d0d11;
    color: #f2f2f5;
    overflow: hidden;
  }

  :global(#app) {
    height: 100%;
  }
</style>
```

(The `<h1>Discify — Paramètres</h1>` page title is dropped — the sidebar's "Discify" brand label plus the OS window titlebar, already showing "Discify — Paramètres" per `tauri.conf.json`'s `title`, cover that role. `height: 100%`/`overflow: hidden` on `html`/`body`/`#app` is added because `.shell` now uses `height: 100vh` internally with its own `.content` scroll area, replacing the old page-level scroll.)

- [ ] **Step 3: Verify it type-checks and builds**

Run: `npx tsc --noEmit && npx vite build`
Expected: no errors.

- [ ] **Step 4: Visual check — full page**

Start the dev server, navigate to `settings.html`, screenshot the full window. Confirm: sidebar shows Compte/Apparence/Comportement with "Apparence" active by default, clicking "Compte" swaps the content pane to `AuthPanel`, clicking "Comportement" swaps to `WindowBehaviorPanel`, and none of the three panels needs the page-level scroll it used to (each fits or scrolls independently within `.content`). Stop the dev server after.

- [ ] **Step 5: Commit**

```bash
git add src/features/settings/SettingsShell.svelte src/settings/App.svelte
git commit -m "Add sidebar-navigated SettingsShell, replacing the single-scroll settings page"
```

---

## Final Verification

- [ ] Run `npx tsc --noEmit && npx vite build` once more from a clean state — expect no errors.
- [ ] Start the dev server, navigate to `settings.html`, click through all three sidebar sections, confirm no console errors beyond the pre-existing `authStore.init()` Tauri-IPC warning that only appears when running outside the real Tauri app (not a regression from this plan). Stop the dev server.
- [ ] `git status` clean, `git log` shows one commit per task above.

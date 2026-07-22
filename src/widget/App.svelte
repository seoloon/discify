<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { getCurrentWindow } from "@tauri-apps/api/window";
  import { PhysicalPosition } from "@tauri-apps/api/dpi";
  import { playerStore } from "../stores/playerStore.svelte";
  import { windowStore } from "../stores/windowStore.svelte";
  import { appearanceStore } from "../stores/appearanceStore.svelte";
  import { paletteStore } from "../stores/paletteStore.svelte";
  import { applyAppearance } from "../features/appearance/applyAppearance";
  import { setWidgetSize } from "../features/widget/windowService";
  import NowPlaying from "../features/player/NowPlaying.svelte";
  import PlayerControls from "../features/player/PlayerControls.svelte";

  let rootEl: HTMLElement;

  // Dragging is implemented entirely ourselves (pointer capture + explicit
  // setPosition calls) instead of relying on Tauri's built-in
  // data-tauri-drag-region/start_dragging, which invokes the OS's native
  // title-bar-drag modal loop — that path never actually moved the window
  // in testing (even after fixing a missing permission for it), and gives
  // no visibility into why. This version is fully under our control: no
  // native modal loop, no attribute-detection edge cases, just mouse delta
  // -> window position, scaled for DPI.
  let dragState: { startScreenX: number; startScreenY: number; startWinX: number; startWinY: number } | null = null;

  function isInteractive(el: EventTarget | null): boolean {
    if (!(el instanceof HTMLElement)) return false;
    return el.closest("button, input, a, select, textarea, [role='button']") !== null;
  }

  async function handlePointerDown(e: PointerEvent) {
    if (windowStore.locked) return;
    if (e.button !== 0) return;
    if (isInteractive(e.target)) return;

    const win = getCurrentWindow();
    const pos = await win.outerPosition();
    const scale = window.devicePixelRatio || 1;
    dragState = {
      startScreenX: e.screenX * scale,
      startScreenY: e.screenY * scale,
      startWinX: pos.x,
      startWinY: pos.y,
    };
    rootEl.setPointerCapture(e.pointerId);
  }

  function handlePointerMove(e: PointerEvent) {
    if (!dragState) return;
    const scale = window.devicePixelRatio || 1;
    const dx = e.screenX * scale - dragState.startScreenX;
    const dy = e.screenY * scale - dragState.startScreenY;
    void getCurrentWindow().setPosition(
      new PhysicalPosition(Math.round(dragState.startWinX + dx), Math.round(dragState.startWinY + dy)),
    );
  }

  function handlePointerUp(e: PointerEvent) {
    if (!dragState) return;
    dragState = null;
    try {
      rootEl.releasePointerCapture(e.pointerId);
    } catch {
      // capture may already be released (e.g. pointercancel fired first)
    }
  }

  let appearance = $derived(appearanceStore.settings);
  let layout = $derived(appearanceStore.layout);
  // macOS/Shell/Discord layouts render their own full-bleed card (window
  // chrome, terminal, status card) rather than sitting on the outer
  // widget's padded background — give them the whole area to themselves.
  let isChromeLayout = $derived(["macos", "shell", "discord"].includes(layout.id));
  let albumArtUrl = $derived(playerStore.raw?.item?.album.images[0]?.url ?? null);

  $effect(() => {
    void paletteStore.syncForUrl(appearance.magic_colors ? albumArtUrl : null);
  });

  $effect(() => {
    if (rootEl) applyAppearance(rootEl, appearance, paletteStore.current);
  });

  // The window otherwise stays stuck at whatever size it happened to be —
  // resize it to fit whenever the layout template changes.
  let lastLayoutId: string | null = null;
  $effect(() => {
    if (layout.id !== lastLayoutId) {
      lastLayoutId = layout.id;
      setWidgetSize(layout.windowSize.width, layout.windowSize.height).catch((e) => {
        console.error("Échec du redimensionnement du widget :", e);
      });
    }
  });

  onMount(() => {
    void playerStore.init();
    void windowStore.init();
    void appearanceStore.init();
  });

  onDestroy(() => {
    playerStore.dispose();
    windowStore.dispose();
    appearanceStore.dispose();
  });

  let copiedError = $state(false);

  async function copyAndDismissError() {
    if (!playerStore.controlError) return;
    try {
      await navigator.clipboard.writeText(playerStore.controlError);
      copiedError = true;
    } catch {
      // clipboard access can fail silently in some webview contexts; the
      // text is still visible on screen either way
    }
    setTimeout(() => {
      copiedError = false;
      playerStore.dismissControlError();
    }, 900);
  }
</script>

<main
  bind:this={rootEl}
  class="widget"
  class:locked={windowStore.locked}
  class:chrome={isChromeLayout}
  onpointerdown={handlePointerDown}
  onpointermove={handlePointerMove}
  onpointerup={handlePointerUp}
  onpointercancel={handlePointerUp}
>
  {#if playerStore.controlError}
    <button class="error-banner" onclick={copyAndDismissError} title="Cliquer pour copier, puis fermer">
      <span class="error-text">{playerStore.controlError}</span>
      <span class="error-action">{copiedError ? "Copié ✓" : "Copier ✕"}</span>
    </button>
  {/if}

  {#if playerStore.status === "playing" || playerStore.status === "paused"}
    <NowPlaying />
    {#if layout.showControls}
      <PlayerControls />
    {/if}
  {:else if playerStore.status === "idle"}
    <p class="hint">Aucune lecture en cours sur Spotify.</p>
  {:else if playerStore.status === "error"}
    <p class="hint error">{playerStore.errorMessage}</p>
  {:else}
    <p class="hint">En attente de connexion Spotify…</p>
  {/if}
</main>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
  }

  .widget {
    position: relative;
    display: flex;
    flex-direction: column;
    font-family: system-ui, sans-serif;
    color: var(--discify-text-primary, #fff);
    background: var(--discify-bg, rgba(20, 20, 24, 0.96));
    border-radius: 12px;
    padding: 10px 14px;
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    -webkit-user-select: none;
    user-select: none;
    transition: background-color 0.3s ease;
    overflow: hidden;
    touch-action: none;
    cursor: grab;
  }

  .widget:active {
    cursor: grabbing;
  }

  .widget.locked {
    cursor: default;
  }

  .widget.chrome {
    padding: 0;
    background: transparent;
  }

  .hint {
    margin: 0;
    padding: 10px 14px;
    box-sizing: border-box;
    opacity: 0.6;
    font-size: 0.85rem;
    color: var(--discify-text-secondary, inherit);
  }

  .hint.error {
    color: #ff8a8a;
    opacity: 0.9;
  }

  .error-banner {
    position: absolute;
    top: 4px;
    left: 8px;
    right: 8px;
    display: flex;
    align-items: center;
    gap: 6px;
    background: rgba(226, 33, 52, 0.94);
    color: #fff;
    font: inherit;
    font-size: 0.68rem;
    padding: 4px 6px 4px 8px;
    border: none;
    border-radius: 6px;
    z-index: 5;
    cursor: pointer;
    text-align: left;
  }

  .error-text {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .error-action {
    flex-shrink: 0;
    opacity: 0.85;
    font-size: 0.62rem;
    background: rgba(255, 255, 255, 0.18);
    padding: 1px 5px;
    border-radius: 4px;
  }
</style>

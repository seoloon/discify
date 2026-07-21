<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { playerStore } from "../stores/playerStore.svelte";
  import { windowStore } from "../stores/windowStore.svelte";
  import { appearanceStore } from "../stores/appearanceStore.svelte";
  import { paletteStore } from "../stores/paletteStore.svelte";
  import { applyAppearance } from "../features/appearance/applyAppearance";
  import { setWidgetSize } from "../features/widget/windowService";
  import NowPlaying from "../features/player/NowPlaying.svelte";
  import PlayerControls from "../features/player/PlayerControls.svelte";

  let rootEl: HTMLElement;

  // Dragging the widget is done entirely through this HTML attribute
  // (no title bar exists since the window is undecorated) — omitting it
  // while locked is what makes "verrouillé" actually prevent moving it.
  let dragRegion = $derived(windowStore.locked ? undefined : "");
  let appearance = $derived(appearanceStore.settings);
  let layout = $derived(appearanceStore.layout);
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
      void setWidgetSize(layout.windowSize.width, layout.windowSize.height);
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
</script>

<main bind:this={rootEl} class="widget" data-tauri-drag-region={dragRegion}>
  {#if playerStore.errorMessage}
    <div class="error-banner" role="alert">{playerStore.errorMessage}</div>
  {/if}

  {#if playerStore.status === "playing" || playerStore.status === "paused"}
    <NowPlaying />
    {#if layout.showControls}
      <PlayerControls />
    {/if}
  {:else if playerStore.status === "idle"}
    <p class="hint" data-tauri-drag-region={dragRegion}>Aucune lecture en cours sur Spotify.</p>
  {:else if playerStore.status === "error"}
    <p class="hint error" data-tauri-drag-region={dragRegion}>{playerStore.errorMessage}</p>
  {:else}
    <p class="hint" data-tauri-drag-region={dragRegion}>En attente de connexion Spotify…</p>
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
  }

  .hint {
    margin: 0;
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
    background: rgba(226, 33, 52, 0.92);
    color: #fff;
    font-size: 0.7rem;
    padding: 4px 8px;
    border-radius: 6px;
    z-index: 5;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }
</style>

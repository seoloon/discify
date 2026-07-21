<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { playerStore } from "../stores/playerStore.svelte";
  import { windowStore } from "../stores/windowStore.svelte";
  import { presetStore } from "../stores/presetStore.svelte";
  import { paletteStore } from "../stores/paletteStore.svelte";
  import { applyTheme } from "../features/theme/applyTheme";
  import NowPlaying from "../features/player/NowPlaying.svelte";
  import PlayerControls from "../features/player/PlayerControls.svelte";

  let rootEl: HTMLElement;

  // Dragging the widget is done entirely through this HTML attribute
  // (no title bar exists since the window is undecorated) — omitting it
  // while locked is what makes "verrouillé" actually prevent moving it.
  let dragRegion = $derived(windowStore.locked ? undefined : "");
  let theme = $derived(presetStore.activeTheme);
  let albumArtUrl = $derived(playerStore.raw?.item?.album.images[0]?.url ?? null);

  $effect(() => {
    void paletteStore.syncForUrl(theme.colors.dynamicColors ? albumArtUrl : null);
  });

  $effect(() => {
    if (rootEl) applyTheme(rootEl, theme, paletteStore.current);
  });

  onMount(() => {
    void playerStore.init();
    void windowStore.init();
    void presetStore.init();
  });

  onDestroy(() => {
    playerStore.dispose();
    windowStore.dispose();
    presetStore.dispose();
  });
</script>

<main
  bind:this={rootEl}
  class="widget"
  class:pulse={theme.effects.pulseOnPlay && playerStore.status === "playing"}
  data-tauri-drag-region={dragRegion}
>
  {#if playerStore.status === "playing" || playerStore.status === "paused"}
    <NowPlaying />
    {#if theme.visibility.controls}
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
    font-family: var(--discify-font-family, system-ui, sans-serif);
    color: var(--discify-text-primary, #fff);
    background: var(--discify-bg, rgba(20, 20, 24, 0.75));
    opacity: var(--discify-opacity, 0.75);
    backdrop-filter: blur(var(--discify-blur, 0)) saturate(var(--discify-saturation, 100%))
      contrast(var(--discify-contrast, 100%));
    -webkit-backdrop-filter: blur(var(--discify-blur, 0)) saturate(var(--discify-saturation, 100%))
      contrast(var(--discify-contrast, 100%));
    border-radius: var(--discify-radius, 12px);
    border: var(--discify-border-width, 0) var(--discify-border-style, none) var(--discify-border-color, transparent);
    box-shadow: var(--discify-shadow, none), var(--discify-glow, none);
    padding: 10px 14px;
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    transform: scale(var(--discify-scale, 1));
    transform-origin: top left;
    -webkit-user-select: none;
    user-select: none;
    transition:
      background-color 0.4s ease,
      border-color 0.4s ease,
      box-shadow 0.4s ease;
  }

  .widget.pulse {
    animation: discify-pulse calc(2s * var(--discify-anim-speed, 1)) ease-in-out infinite;
  }

  @keyframes discify-pulse {
    0%,
    100% {
      box-shadow: var(--discify-shadow, none), var(--discify-glow, none);
    }
    50% {
      box-shadow:
        var(--discify-shadow, none),
        0 0 calc(24px * var(--discify-anim-intensity, 0.6)) var(--discify-accent, #1db954);
    }
  }

  @media (prefers-reduced-motion: reduce) {
    .widget.pulse {
      animation: none;
    }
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
</style>

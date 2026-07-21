<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { playerStore } from "../stores/playerStore.svelte";
  import { windowStore } from "../stores/windowStore.svelte";
  import NowPlaying from "../features/player/NowPlaying.svelte";
  import PlayerControls from "../features/player/PlayerControls.svelte";

  // Dragging the widget is done entirely through this HTML attribute
  // (no title bar exists since the window is undecorated) — omitting it
  // while locked is what makes "verrouillé" actually prevent moving it.
  let dragRegion = $derived(windowStore.locked ? undefined : "");

  onMount(() => {
    void playerStore.init();
    void windowStore.init();
  });

  onDestroy(() => {
    playerStore.dispose();
    windowStore.dispose();
  });
</script>

<main class="widget" data-tauri-drag-region={dragRegion}>
  {#if playerStore.status === "playing" || playerStore.status === "paused"}
    <NowPlaying />
    <PlayerControls />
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
    font-family: system-ui, sans-serif;
    color: #fff;
    background: rgba(20, 20, 24, 0.75);
    border-radius: 12px;
    padding: 10px 14px;
    box-sizing: border-box;
    width: 100%;
    height: 100%;
    -webkit-user-select: none;
    user-select: none;
  }

  .hint {
    margin: 0;
    opacity: 0.6;
    font-size: 0.85rem;
  }

  .hint.error {
    color: #ff8a8a;
    opacity: 0.9;
  }
</style>

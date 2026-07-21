<script lang="ts">
  import { playerStore } from "../../stores/playerStore.svelte";

  let shuffleOn = $derived(playerStore.raw?.shuffle_state ?? false);
  let repeatMode = $derived(playerStore.raw?.repeat_state ?? "off");
  let volume = $derived(playerStore.raw?.device.volume_percent ?? 100);

  function handleVolumeInput(e: Event) {
    const value = Number((e.target as HTMLInputElement).value);
    void playerStore.setVolume(value);
  }
</script>

<div class="controls">
  <button
    class="icon-btn"
    class:active={shuffleOn}
    onclick={() => playerStore.toggleShuffle()}
    title="Aléatoire"
    aria-label="Activer ou désactiver la lecture aléatoire"
  >
    🔀
  </button>
  <button
    class="icon-btn"
    onclick={() => playerStore.skipPrevious()}
    title="Morceau précédent"
    aria-label="Morceau précédent"
  >
    ⏮
  </button>
  <button
    class="icon-btn primary"
    onclick={() => playerStore.togglePlayPause()}
    disabled={playerStore.pendingAction}
    title={playerStore.isPlaying ? "Mettre en pause" : "Lire"}
    aria-label={playerStore.isPlaying ? "Mettre en pause" : "Lire"}
  >
    {playerStore.isPlaying ? "⏸" : "▶"}
  </button>
  <button
    class="icon-btn"
    onclick={() => playerStore.skipNext()}
    title="Morceau suivant"
    aria-label="Morceau suivant"
  >
    ⏭
  </button>
  <button
    class="icon-btn"
    class:active={repeatMode !== "off"}
    onclick={() => playerStore.cycleRepeat()}
    title={`Répétition : ${repeatMode}`}
    aria-label="Changer le mode de répétition"
  >
    {repeatMode === "track" ? "🔂" : "🔁"}
  </button>
  <input
    class="volume"
    type="range"
    min="0"
    max="100"
    value={volume}
    oninput={handleVolumeInput}
    aria-label="Volume"
  />
</div>

<style>
  .controls {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 6px;
  }

  .icon-btn {
    background: none;
    border: none;
    color: inherit;
    cursor: pointer;
    font-size: 0.9rem;
    padding: 2px 4px;
    border-radius: 4px;
    opacity: 0.75;
    line-height: 1;
  }

  .icon-btn:hover {
    opacity: 1;
    background: rgba(255, 255, 255, 0.08);
  }

  .icon-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .icon-btn.primary {
    font-size: 1.05rem;
    opacity: 1;
  }

  .icon-btn.active {
    color: #1db954;
    opacity: 1;
  }

  .volume {
    width: 60px;
    margin-left: auto;
    accent-color: #1db954;
  }
</style>

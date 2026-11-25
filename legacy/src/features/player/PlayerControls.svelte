<script lang="ts">
  import { playerStore } from "../../stores/playerStore.svelte";
  import Icon from "./Icon.svelte";
  import DeviceSelector from "../devices/DeviceSelector.svelte";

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
    <Icon name="shuffle" size={14} />
  </button>
  <button
    class="icon-btn"
    onclick={() => playerStore.skipPrevious()}
    title="Morceau précédent"
    aria-label="Morceau précédent"
  >
    <Icon name="previous" size={16} />
  </button>
  <button
    class="icon-btn primary"
    onclick={() => playerStore.togglePlayPause()}
    disabled={playerStore.pendingAction}
    title={playerStore.isPlaying ? "Mettre en pause" : "Lire"}
    aria-label={playerStore.isPlaying ? "Mettre en pause" : "Lire"}
  >
    <Icon name={playerStore.isPlaying ? "pause" : "play"} size={18} />
  </button>
  <button
    class="icon-btn"
    onclick={() => playerStore.skipNext()}
    title="Morceau suivant"
    aria-label="Morceau suivant"
  >
    <Icon name="next" size={16} />
  </button>
  <button
    class="icon-btn"
    class:active={repeatMode !== "off"}
    onclick={() => playerStore.cycleRepeat()}
    title={`Répétition : ${repeatMode}`}
    aria-label="Changer le mode de répétition"
  >
    <Icon name={repeatMode === "track" ? "repeat-one" : "repeat"} size={14} />
  </button>
  <div class="volume-row">
    <Icon name="volume" size={13} />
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
  <DeviceSelector />
</div>

<style>
  .controls {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 6px;
    flex-shrink: 0;
  }

  .icon-btn {
    background: none;
    border: none;
    color: inherit;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 4px;
    border-radius: 6px;
    opacity: 0.75;
    line-height: 1;
    transition:
      transform 0.15s ease,
      opacity 0.15s ease,
      background-color 0.15s ease;
  }

  .icon-btn:hover {
    opacity: 1;
    background: rgba(255, 255, 255, 0.08);
    transform: scale(1.08);
  }

  @media (prefers-reduced-motion: reduce) {
    .icon-btn:hover {
      transform: none;
    }
  }

  .icon-btn:disabled {
    opacity: 0.4;
    cursor: not-allowed;
  }

  .icon-btn.primary {
    opacity: 1;
  }

  .icon-btn.active {
    color: var(--discify-accent, #1db954);
    opacity: 1;
  }

  .volume-row {
    display: flex;
    align-items: center;
    gap: 4px;
    margin-left: auto;
    opacity: 0.75;
  }

  .volume {
    width: 56px;
    accent-color: var(--discify-accent, #1db954);
  }
</style>

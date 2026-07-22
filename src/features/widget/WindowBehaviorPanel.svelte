<script lang="ts">
  import { onMount } from "svelte";
  import { windowStore } from "../../stores/windowStore.svelte";
  import ToggleSwitch from "../settings/ToggleSwitch.svelte";

  onMount(() => {
    void windowStore.init();
  });
</script>

<section class="panel">
  <h2>Comportement de la fenêtre</h2>

  <ToggleSwitch
    title="Verrouiller le widget"
    desc="Empêche de le déplacer accidentellement."
    checked={windowStore.locked}
    onchange={(v) => windowStore.setLocked(v)}
  />

  <ToggleSwitch
    title="Click-through"
    desc="Les clics traversent le widget."
    checked={windowStore.clickThrough}
    onchange={(v) => windowStore.setClickThrough(v)}
  />

  <ToggleSwitch
    title="Autoriser le redimensionnement"
    checked={windowStore.resizable}
    onchange={(v) => windowStore.setResizable(v)}
  />

  {#if windowStore.resizable && windowStore.sizeScale !== 1}
    <button class="reset-size" onclick={() => windowStore.setSizeScale(1)}>
      Réinitialiser la taille ({Math.round(windowStore.sizeScale * 100)}% → 100%)
    </button>
  {/if}

  <ToggleSwitch
    title="Masquer automatiquement le widget en pause"
    checked={windowStore.hideOnPause}
    onchange={(v) => windowStore.setHideOnPause(v)}
  />

  {#if windowStore.hideOnPause}
    <label class="delay-row">
      Délai avant masquage
      <input
        type="range"
        min="0"
        max="300"
        step="5"
        value={windowStore.hideOnPauseDelaySeconds}
        oninput={(e) => windowStore.setHideOnPauseDelay(Number((e.target as HTMLInputElement).value))}
      />
      <span>{windowStore.hideOnPauseDelaySeconds}s</span>
    </label>
  {/if}

  <ToggleSwitch
    title="Lancer avec Spotify"
    checked={windowStore.launchWithSpotify}
    onchange={(v) => windowStore.setLaunchWithSpotify(v)}
  />

  {#if windowStore.launchWithSpotify}
    <p class="hint">
      Le widget s'affiche automatiquement à l'ouverture de Spotify et se
      masque à sa fermeture. Discify reste actif en arrière-plan (icône dans
      la zone de notification) pour pouvoir réagir au prochain lancement, et
      démarre désormais lui-même avec Windows.
    </p>
  {/if}

  {#if windowStore.clickThrough}
    <p class="hint">
      Le widget ignore désormais les clics — utilisez le raccourci
      <code>Ctrl+Alt+D</code> ou l'icône de la zone de notification pour le
      masquer/afficher, et revenez ici pour désactiver le click-through.
    </p>
  {/if}
</section>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
  }

  h2 {
    margin: 0;
    font-size: 1.1rem;
  }

  .reset-size {
    align-self: flex-start;
    margin-left: 1.5rem;
    background: rgba(255, 255, 255, 0.1);
    color: inherit;
    border: none;
    font: inherit;
    font-size: 0.8rem;
    padding: 0.3rem 0.6rem;
    border-radius: 6px;
    cursor: pointer;
  }

  .reset-size:hover {
    background: rgba(255, 255, 255, 0.16);
  }

  .delay-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.85rem;
    margin-left: 1.5rem;
  }

  .delay-row span {
    min-width: 2.5em;
  }

  .hint {
    font-size: 0.8rem;
    opacity: 0.8;
    background: #1c1c22;
    padding: 0.5rem 0.65rem;
    border-radius: 6px;
    margin: 0;
  }

  code {
    background: rgba(255, 255, 255, 0.1);
    padding: 0.1rem 0.3rem;
    border-radius: 4px;
  }

  input[type="range"] {
    accent-color: #a855f7;
  }
</style>

<script lang="ts">
  import { onMount } from "svelte";
  import { windowStore } from "../../stores/windowStore.svelte";

  onMount(() => {
    void windowStore.init();
  });
</script>

<section class="panel">
  <h2>Comportement de la fenêtre</h2>

  <label class="toggle-row">
    <input
      type="checkbox"
      checked={windowStore.locked}
      onchange={(e) => windowStore.setLocked((e.target as HTMLInputElement).checked)}
    />
    Verrouiller le widget (empêche de le déplacer accidentellement)
  </label>

  <label class="toggle-row">
    <input
      type="checkbox"
      checked={windowStore.clickThrough}
      onchange={(e) => windowStore.setClickThrough((e.target as HTMLInputElement).checked)}
    />
    Click-through (les clics traversent le widget)
  </label>

  <label class="toggle-row">
    <input
      type="checkbox"
      checked={windowStore.resizable}
      onchange={(e) => windowStore.setResizable((e.target as HTMLInputElement).checked)}
    />
    Autoriser le redimensionnement
  </label>

  {#if windowStore.resizable && windowStore.sizeScale !== 1}
    <button class="reset-size" onclick={() => windowStore.setSizeScale(1)}>
      Réinitialiser la taille ({Math.round(windowStore.sizeScale * 100)}% → 100%)
    </button>
  {/if}

  <label class="toggle-row">
    <input
      type="checkbox"
      checked={windowStore.hideOnPause}
      onchange={(e) => windowStore.setHideOnPause((e.target as HTMLInputElement).checked)}
    />
    Masquer automatiquement le widget en pause
  </label>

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

  <label class="toggle-row">
    <input
      type="checkbox"
      checked={windowStore.launchWithSpotify}
      onchange={(e) => windowStore.setLaunchWithSpotify((e.target as HTMLInputElement).checked)}
    />
    Lancer avec Spotify
  </label>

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

  .toggle-row {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    font-size: 0.9rem;
    cursor: pointer;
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
    accent-color: #1db954;
  }
</style>

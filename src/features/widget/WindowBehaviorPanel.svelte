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

  .hint {
    font-size: 0.8rem;
    opacity: 0.7;
    background: #f2f2f2;
    padding: 0.5rem 0.65rem;
    border-radius: 6px;
    margin: 0;
  }

  code {
    background: rgba(0, 0, 0, 0.08);
    padding: 0.1rem 0.3rem;
    border-radius: 4px;
  }
</style>

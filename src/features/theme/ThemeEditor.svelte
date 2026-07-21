<script lang="ts">
  import { presetStore } from "../../stores/presetStore.svelte";

  let isEditable = $derived(!presetStore.activePresetIsBuiltIn);
  let localTheme = $state(structuredClone(presetStore.activeTheme));
  let debounceTimer: ReturnType<typeof setTimeout> | undefined;

  $effect(() => {
    localTheme = structuredClone(presetStore.activeTheme);
  });

  function scheduleSave() {
    if (!isEditable) return;
    clearTimeout(debounceTimer);
    const id = presetStore.activeId;
    const snapshot = structuredClone(localTheme);
    debounceTimer = setTimeout(() => {
      void presetStore.updateTheme(id, snapshot);
    }, 300);
  }

  async function duplicateAndEdit() {
    await presetStore.duplicate(presetStore.activeId, `${presetStore.allPresets.find((p) => p.id === presetStore.activeId)?.name ?? "Preset"} (copie)`);
  }
</script>

<section class="panel">
  <h2>Personnaliser le preset actif</h2>

  {#if !isEditable}
    <p class="hint">
      Ce preset est intégré et non modifiable directement.
      <button class="link" onclick={duplicateAndEdit}>Dupliquer pour le personnaliser</button>
    </p>
  {/if}

  <fieldset disabled={!isEditable}>
    <label class="toggle-row">
      <input type="checkbox" bind:checked={localTheme.colors.dynamicColors} onchange={scheduleSave} />
      Couleurs dynamiques (extraites de la pochette)
    </label>

    {#if !localTheme.colors.dynamicColors}
      <div class="row">
        <label>
          Fond
          <input type="color" bind:value={localTheme.colors.background} oninput={scheduleSave} />
        </label>
        <label>
          Accent
          <input type="color" bind:value={localTheme.colors.accent} oninput={scheduleSave} />
        </label>
      </div>
    {/if}

    <div class="row">
      <label class="slider-label">
        Opacité du fond
        <input type="range" min="0" max="1" step="0.05" bind:value={localTheme.surface.opacity} oninput={scheduleSave} />
      </label>
      <label class="slider-label">
        Flou (glassmorphism)
        <input type="range" min="0" max="30" step="1" bind:value={localTheme.surface.blur} oninput={scheduleSave} />
      </label>
    </div>

    <div class="row">
      <label>
        Forme
        <select bind:value={localTheme.layout.shape} onchange={scheduleSave}>
          <option value="square">Carrée</option>
          <option value="rounded">Arrondie</option>
          <option value="pill">Capsule</option>
          <option value="card">Carte</option>
        </select>
      </label>
      <label>
        Orientation
        <select bind:value={localTheme.layout.orientation} onchange={scheduleSave}>
          <option value="horizontal">Horizontale</option>
          <option value="vertical">Verticale</option>
        </select>
      </label>
    </div>

    <div class="row">
      <label class="slider-label">
        Rayon des angles
        <input type="range" min="0" max="60" step="1" bind:value={localTheme.layout.borderRadius} oninput={scheduleSave} />
      </label>
      <label class="slider-label">
        Taille de la pochette
        <input type="range" min="16" max="200" step="4" bind:value={localTheme.layout.artSize} oninput={scheduleSave} />
      </label>
    </div>

    <div class="row">
      <label class="toggle-row">
        <input type="checkbox" bind:checked={localTheme.surface.shadow} onchange={scheduleSave} />
        Ombre
      </label>
      <label class="toggle-row">
        <input type="checkbox" bind:checked={localTheme.surface.glow} onchange={scheduleSave} />
        Glow du contour
      </label>
    </div>

    <h3>Effets</h3>
    <div class="row">
      <label class="toggle-row">
        <input type="checkbox" bind:checked={localTheme.effects.pulseOnPlay} onchange={scheduleSave} />
        Pulsation en lecture
      </label>
      <label class="toggle-row">
        <input type="checkbox" bind:checked={localTheme.effects.albumGlow} onchange={scheduleSave} />
        Glow de la pochette
      </label>
    </div>
    <div class="row">
      <label class="toggle-row">
        <input type="checkbox" bind:checked={localTheme.effects.progressGlow} onchange={scheduleSave} />
        Barre de progression lumineuse
      </label>
      <label class="toggle-row">
        <input type="checkbox" bind:checked={localTheme.effects.vinylMode} onchange={scheduleSave} />
        Mode vinyle (rotation)
      </label>
    </div>
    <div class="row">
      <label class="toggle-row">
        <input type="checkbox" bind:checked={localTheme.effects.marquee} onchange={scheduleSave} />
        Défilement des titres trop longs
      </label>
    </div>
    <div class="row">
      <label class="slider-label">
        Vitesse des animations
        <input type="range" min="0.25" max="3" step="0.05" bind:value={localTheme.effects.animationSpeed} oninput={scheduleSave} />
      </label>
      <label class="slider-label">
        Intensité des effets
        <input type="range" min="0" max="1" step="0.05" bind:value={localTheme.effects.intensity} oninput={scheduleSave} />
      </label>
    </div>

    <h3>Éléments visibles</h3>
    <div class="visibility-grid">
      {#each Object.keys(localTheme.visibility) as key (key)}
        <label class="toggle-row">
          <input
            type="checkbox"
            checked={localTheme.visibility[key as keyof typeof localTheme.visibility]}
            onchange={(e) => {
              localTheme.visibility[key as keyof typeof localTheme.visibility] = (e.target as HTMLInputElement).checked;
              scheduleSave();
            }}
          />
          {key}
        </label>
      {/each}
    </div>
  </fieldset>

  <p class="hint small">D'autres réglages (typographie, dégradé, bordures fines) restent accessibles via export/import JSON.</p>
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

  h3 {
    margin: 0.4rem 0 0;
    font-size: 0.9rem;
  }

  fieldset {
    border: none;
    padding: 0;
    margin: 0;
    display: flex;
    flex-direction: column;
    gap: 0.5rem;
  }

  fieldset:disabled {
    opacity: 0.5;
  }

  .row {
    display: flex;
    gap: 1rem;
    flex-wrap: wrap;
  }

  .row > label {
    display: flex;
    flex-direction: column;
    gap: 0.2rem;
    font-size: 0.8rem;
  }

  .slider-label {
    flex: 1;
    min-width: 140px;
  }

  .toggle-row {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    font-size: 0.85rem;
    cursor: pointer;
  }

  .visibility-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(110px, 1fr));
    gap: 0.3rem;
  }

  .hint {
    font-size: 0.8rem;
    opacity: 0.75;
    margin: 0;
  }

  .hint.small {
    font-size: 0.72rem;
    opacity: 0.55;
  }

  .link {
    background: none;
    border: none;
    color: #1db954;
    text-decoration: underline;
    cursor: pointer;
    font: inherit;
    padding: 0;
  }
</style>

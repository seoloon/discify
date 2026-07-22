<script lang="ts">
  import { onMount } from "svelte";
  import { appearanceStore } from "../../stores/appearanceStore.svelte";
  import { LAYOUTS } from "./layouts";
  import LayoutThumbnail from "./LayoutThumbnail.svelte";
  import CoverShapeThumbnail from "./CoverShapeThumbnail.svelte";

  onMount(() => {
    void appearanceStore.init();
  });

  const coverShapes = [
    { id: "square", name: "Carrée" },
    { id: "canvas", name: "Canvas" },
    { id: "vinyl", name: "Vinyle" },
    { id: "none", name: "Aucune" },
  ] as const;

  const tintSwatches = [
    "#1db954",
    "#2dd4bf",
    "#a3e635",
    "#eab308",
    "#f97316",
    "#ef4444",
    "#ec4899",
    "#a855f7",
  ];

  let opacityPercent = $derived(Math.round(appearanceStore.settings.opacity * 100));

  function handleOpacityInput(e: Event) {
    const percent = Number((e.target as HTMLInputElement).value);
    void appearanceStore.setOpacity(percent / 100);
  }

  function handleCustomTint(e: Event) {
    void appearanceStore.setTintColor((e.target as HTMLInputElement).value);
  }
</script>

<section class="customization">
  <h2>Personnalisation</h2>

  <div class="block">
    <h3>Apparence</h3>

    <p class="label">Apparence du lecteur</p>
    <div class="card-grid">
      {#each LAYOUTS as layout (layout.id)}
        <button
          class="card"
          class:active={appearanceStore.settings.player_layout === layout.id}
          onclick={() => appearanceStore.setPlayerLayout(layout.id)}
          title={layout.description}
        >
          {#if layout.badge}<span class="badge">{layout.badge}</span>{/if}
          <LayoutThumbnail {layout} />
          <span class="card-name">{layout.name}</span>
        </button>
      {/each}
    </div>

    <p class="label">Apparence de la pochette</p>
    <div class="card-grid">
      {#each coverShapes as shape (shape.id)}
        <button
          class="card small"
          class:active={appearanceStore.settings.cover_shape === shape.id}
          onclick={() => appearanceStore.setCoverShape(shape.id)}
        >
          <CoverShapeThumbnail shape={shape.id} />
          <span class="card-name">{shape.name}</span>
        </button>
      {/each}
    </div>
  </div>

  <div class="block">
    <h3>Pochette</h3>

    <label class="toggle-row">
      <span>
        <span class="toggle-title">Glow de la pochette</span>
        <span class="toggle-desc">Ajoute une lueur autour de la pochette.</span>
      </span>
      <input
        type="checkbox"
        checked={appearanceStore.settings.cover_glow}
        onchange={(e) => appearanceStore.setCoverGlow((e.target as HTMLInputElement).checked)}
      />
    </label>

    <label class="toggle-row">
      <span>
        <span class="toggle-title">Flou d'arrière-plan</span>
        <span class="toggle-desc">Utilise une version floutée de la pochette en fond.</span>
      </span>
      <input
        type="checkbox"
        checked={appearanceStore.settings.cover_blur}
        onchange={(e) => appearanceStore.setCoverBlur((e.target as HTMLInputElement).checked)}
      />
    </label>
  </div>

  <div class="block">
    <h3>Couleurs</h3>

    <label class="toggle-row">
      <span>
        <span class="toggle-title">Couleurs dynamiques</span>
        <span class="toggle-desc">Extraites automatiquement de la pochette en cours.</span>
      </span>
      <input
        type="checkbox"
        checked={appearanceStore.settings.magic_colors}
        onchange={(e) => appearanceStore.setMagicColors((e.target as HTMLInputElement).checked)}
      />
    </label>

    {#if appearanceStore.settings.magic_colors}
      <label class="toggle-row">
        <span>
          <span class="toggle-title">Colorer tout le fond</span>
          <span class="toggle-desc">
            Désactive pour garder un fond neutre et n'appliquer la couleur dynamique qu'à l'accent.
          </span>
        </span>
        <input
          type="checkbox"
          checked={appearanceStore.settings.dynamic_background}
          onchange={(e) => appearanceStore.setDynamicBackground((e.target as HTMLInputElement).checked)}
        />
      </label>
    {/if}

    <p class="label">Thème</p>
    <div class="card-grid two-cols">
      <button
        class="card small"
        class:active={appearanceStore.settings.theme_mode === "dark"}
        onclick={() => appearanceStore.setThemeMode("dark")}
      >
        <span class="card-name">Sombre</span>
      </button>
      <button
        class="card small"
        class:active={appearanceStore.settings.theme_mode === "light"}
        onclick={() => appearanceStore.setThemeMode("light")}
      >
        <span class="card-name">Clair</span>
      </button>
    </div>

    {#if !appearanceStore.settings.magic_colors}
      <p class="label">Couleur d'accent</p>
      <div class="swatches">
        {#each tintSwatches as color (color)}
          <button
            class="swatch"
            class:active={appearanceStore.settings.tint_color === color}
            style={`background: ${color}`}
            onclick={() => appearanceStore.setTintColor(color)}
            aria-label={`Couleur ${color}`}
          ></button>
        {/each}
        <input
          class="swatch custom"
          type="color"
          value={appearanceStore.settings.tint_color}
          oninput={handleCustomTint}
          aria-label="Couleur personnalisée"
        />
      </div>
    {/if}
  </div>

  <div class="block">
    <h3>Fond</h3>
    <label class="slider-row">
      <span>Opacité</span>
      <input type="range" min="20" max="100" step="1" value={opacityPercent} oninput={handleOpacityInput} />
      <span class="value">{opacityPercent}%</span>
    </label>
  </div>
</section>

<style>
  .customization {
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
    background: #131318;
    border-radius: 14px;
    padding: 1.25rem 1.5rem 1.5rem;
    color: #f2f2f5;
  }

  h2 {
    margin: 0;
    font-size: 1.3rem;
    font-weight: 700;
  }

  .block {
    display: flex;
    flex-direction: column;
    gap: 0.6rem;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
    padding-top: 1rem;
  }

  .block:first-of-type {
    border-top: none;
    padding-top: 0;
  }

  h3 {
    margin: 0;
    font-size: 0.95rem;
    font-weight: 600;
  }

  .label {
    margin: 0.2rem 0 0;
    font-size: 0.7rem;
    letter-spacing: 0.06em;
    text-transform: uppercase;
    color: #9a9aa5;
  }

  .card-grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(84px, 1fr));
    gap: 0.6rem;
  }

  .card-grid.two-cols {
    grid-template-columns: repeat(2, 1fr);
    max-width: 220px;
  }

  .card {
    position: relative;
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 0.4rem;
    background: #1c1c22;
    border: 2px solid transparent;
    border-radius: 10px;
    padding: 0.6rem 0.5rem;
    cursor: pointer;
    color: inherit;
  }

  .card:hover {
    background: #212128;
  }

  .card.active {
    border-color: #a855f7;
    box-shadow: 0 0 0 1px #a855f7, 0 0 16px rgba(168, 85, 247, 0.35);
  }

  .card.small {
    padding: 0.5rem;
  }

  .card-name {
    font-size: 0.72rem;
    color: #d4d4da;
  }

  .badge {
    position: absolute;
    top: -6px;
    right: -6px;
    background: #6d28d9;
    color: #fff;
    font-size: 0.55rem;
    font-weight: 700;
    padding: 1px 5px;
    border-radius: 999px;
  }

  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    cursor: pointer;
  }

  .toggle-title {
    display: block;
    font-size: 0.85rem;
  }

  .toggle-desc {
    display: block;
    font-size: 0.72rem;
    color: #9a9aa5;
    margin-top: 1px;
  }

  input[type="checkbox"] {
    appearance: none;
    width: 34px;
    height: 20px;
    border-radius: 999px;
    background: #3a3a42;
    position: relative;
    cursor: pointer;
    flex-shrink: 0;
    transition: background 0.15s ease;
  }

  input[type="checkbox"]::before {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.15s ease;
  }

  input[type="checkbox"]:checked {
    background: #1db954;
  }

  input[type="checkbox"]:checked::before {
    transform: translateX(14px);
  }

  .swatches {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    flex-wrap: wrap;
  }

  .swatch {
    width: 24px;
    height: 24px;
    border-radius: 999px;
    border: 2px solid transparent;
    cursor: pointer;
    padding: 0;
  }

  .swatch.active {
    border-color: #fff;
  }

  .swatch.custom {
    background: conic-gradient(red, yellow, lime, cyan, blue, magenta, red);
    padding: 0;
  }

  .slider-row {
    display: flex;
    align-items: center;
    gap: 0.6rem;
    font-size: 0.85rem;
  }

  .slider-row input[type="range"] {
    flex: 1;
    accent-color: #1db954;
  }

  .slider-row .value {
    min-width: 2.8em;
    text-align: right;
    color: #9a9aa5;
    font-size: 0.78rem;
  }
</style>

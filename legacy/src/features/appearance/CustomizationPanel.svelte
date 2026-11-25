<script lang="ts">
  import { onMount } from "svelte";
  import { appearanceStore } from "../../stores/appearanceStore.svelte";
  import { windowStore } from "../../stores/windowStore.svelte";
  import { LAYOUTS } from "./layouts";
  import LayoutThumbnail from "./LayoutThumbnail.svelte";
  import CoverShapeThumbnail from "./CoverShapeThumbnail.svelte";
  import ToggleSwitch from "../settings/ToggleSwitch.svelte";

  onMount(() => {
    void appearanceStore.init();
  });

  let reloaded = $state(false);

  async function handleReloadWidget() {
    await windowStore.reloadWidget();
    reloaded = true;
    setTimeout(() => (reloaded = false), 1500);
  }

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

  let funkyIntensityPercent = $derived(Math.round(appearanceStore.settings.funky_mode_intensity * 100));
  let funkySpeedPercent = $derived(Math.round(appearanceStore.settings.funky_mode_speed * 100));
  let funkyBeatEmphasisPercent = $derived(Math.round(appearanceStore.settings.funky_mode_beat_emphasis * 100));

  function handleFunkyIntensityInput(e: Event) {
    void appearanceStore.setFunkyIntensity(Number((e.target as HTMLInputElement).value) / 100);
  }

  function handleFunkySpeedInput(e: Event) {
    void appearanceStore.setFunkySpeed(Number((e.target as HTMLInputElement).value) / 100);
  }

  function handleFunkyBeatEmphasisInput(e: Event) {
    void appearanceStore.setFunkyBeatEmphasis(Number((e.target as HTMLInputElement).value) / 100);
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

    <ToggleSwitch
      title="Glow de la pochette"
      desc="Ajoute une lueur autour de la pochette."
      checked={appearanceStore.settings.cover_glow}
      onchange={(v) => appearanceStore.setCoverGlow(v)}
    />

    <ToggleSwitch
      title="Flou d'arrière-plan"
      desc="Utilise une version floutée de la pochette en fond."
      checked={appearanceStore.settings.cover_blur}
      onchange={(v) => appearanceStore.setCoverBlur(v)}
    />
  </div>

  <div class="block">
    <h3>Couleurs</h3>

    <ToggleSwitch
      title="Couleurs dynamiques"
      desc="Extraites automatiquement de la pochette en cours."
      checked={appearanceStore.settings.magic_colors}
      onchange={(v) => appearanceStore.setMagicColors(v)}
    />

    {#if appearanceStore.settings.magic_colors}
      <ToggleSwitch
        title="Colorer tout le fond"
        desc="Désactive pour garder un fond neutre et n'appliquer la couleur dynamique qu'à l'accent."
        checked={appearanceStore.settings.dynamic_background}
        onchange={(v) => appearanceStore.setDynamicBackground(v)}
      />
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

  <div class="block funky-block">
    <h3 class="funky-title">🪩 Funky Mode</h3>

    <ToggleSwitch
      title="Activer le Funky Mode"
      desc="Transforme votre setup en boîte de nuit : les bords de vos écrans s'illuminent et pulsent en rythme avec la musique."
      checked={appearanceStore.settings.funky_mode}
      onchange={(v) => appearanceStore.setFunkyMode(v)}
    />

    {#if appearanceStore.settings.funky_mode}
      <p class="label">Source des couleurs</p>
      <div class="card-grid three-cols">
        <button
          class="card small"
          class:active={appearanceStore.settings.funky_mode_color_source === "cover"}
          onclick={() => appearanceStore.setFunkyColorSource("cover")}
        >
          <span class="card-name">🎨 Pochette</span>
        </button>
        <button
          class="card small"
          class:active={appearanceStore.settings.funky_mode_color_source === "random"}
          onclick={() => appearanceStore.setFunkyColorSource("random")}
        >
          <span class="card-name">🌈 RGB aléatoire</span>
        </button>
        <button
          class="card small"
          class:active={appearanceStore.settings.funky_mode_color_source === "solid"}
          onclick={() => appearanceStore.setFunkyColorSource("solid")}
        >
          <span class="card-name">🟣 Couleur unie</span>
        </button>
      </div>

      {#if appearanceStore.settings.funky_mode_color_source === "solid"}
        <p class="label">Couleur</p>
        <div class="swatches">
          {#each tintSwatches as color (color)}
            <button
              class="swatch"
              class:active={appearanceStore.settings.funky_mode_custom_color === color}
              style={`background: ${color}`}
              onclick={() => appearanceStore.setFunkyCustomColor(color)}
              aria-label={`Couleur ${color}`}
            ></button>
          {/each}
          <input
            class="swatch custom"
            type="color"
            value={appearanceStore.settings.funky_mode_custom_color}
            oninput={(e) => appearanceStore.setFunkyCustomColor((e.target as HTMLInputElement).value)}
            aria-label="Couleur personnalisée"
          />
        </div>
      {/if}

      <label class="slider-row">
        <span>Intensité</span>
        <input type="range" min="40" max="200" step="5" value={funkyIntensityPercent} oninput={handleFunkyIntensityInput} />
        <span class="value">{funkyIntensityPercent}%</span>
      </label>

      <label class="slider-row">
        <span>Vitesse</span>
        <input type="range" min="50" max="250" step="5" value={funkySpeedPercent} oninput={handleFunkySpeedInput} />
        <span class="value">{funkySpeedPercent}%</span>
      </label>

      <ToggleSwitch
        title="Beat marqué"
        desc="Le 4e temps de la mesure frappe plus fort que les autres."
        checked={appearanceStore.settings.funky_mode_beat_emphasis_enabled}
        onchange={(v) => appearanceStore.setFunkyBeatEmphasisEnabled(v)}
      />

      {#if appearanceStore.settings.funky_mode_beat_emphasis_enabled}
        <label class="slider-row">
          <span>Intensité du beat</span>
          <input
            type="range"
            min="100"
            max="300"
            step="10"
            value={funkyBeatEmphasisPercent}
            oninput={handleFunkyBeatEmphasisInput}
          />
          <span class="value">{funkyBeatEmphasisPercent}%</span>
        </label>
      {/if}

      <ToggleSwitch
        title="Mode strobo"
        desc="Flash brut, sans fondu, à la place du pulse smooth."
        checked={appearanceStore.settings.funky_mode_strobe}
        onchange={(v) => appearanceStore.setFunkyStrobe(v)}
      />

      {#if appearanceStore.settings.funky_mode_strobe}
        <p class="hint strobe-warning">
          ⚠️ Le mode strobo produit des flashs brefs et intenses sur tous vos
          écrans — évitez-le en cas de sensibilité aux flashs lumineux
          (épilepsie photosensible).
        </p>
      {/if}

      <ToggleSwitch
        title="🔥 Brûle mes yeux"
        desc="Ajoute des faisceaux laser tournants et des projecteurs mouvants par-dessus le pulse."
        checked={appearanceStore.settings.funky_mode_burn_eyes}
        onchange={(v) => appearanceStore.setFunkyBurnEyes(v)}
      />

      {#if appearanceStore.settings.funky_mode_burn_eyes}
        <p class="hint strobe-warning">
          ⚠️ Lasers et projecteurs en mouvement constant sur tous vos écrans —
          encore plus intense combiné au mode strobo. À éviter en cas de
          sensibilité aux flashs lumineux.
        </p>
      {/if}

      <p class="hint">
        S'affiche sur tous les écrans, sans jamais bloquer vos clics. Ça part
        en vrille ? <code>Ctrl+Alt+F</code> coupe le Funky Mode instantanément,
        même en pleine réunion.
      </p>
    {/if}
  </div>

  <div class="block">
    <h3>Dépannage</h3>
    <p class="label" style="text-transform: none; letter-spacing: normal; font-size: 0.78rem;">
      Si le widget disparaît sans raison apparente, ce bouton le réaffiche et le recharge.
    </p>
    <button class="reload-btn" onclick={handleReloadWidget}>
      {reloaded ? "Rechargé ✓" : "Recharger le widget"}
    </button>
  </div>
</section>

<style>
  .customization {
    display: flex;
    flex-direction: column;
    gap: 1.25rem;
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

  .card-grid.three-cols {
    grid-template-columns: repeat(3, 1fr);
    max-width: 340px;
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
    accent-color: #a855f7;
  }

  .slider-row .value {
    min-width: 2.8em;
    text-align: right;
    color: #9a9aa5;
    font-size: 0.78rem;
  }

  .reload-btn {
    align-self: flex-start;
    background: #1c1c22;
    color: #f2f2f5;
    border: 1px solid #2c2c34;
    border-radius: 8px;
    padding: 0.5rem 0.9rem;
    font: inherit;
    font-size: 0.82rem;
    cursor: pointer;
  }

  .reload-btn:hover {
    border-color: #a855f7;
  }

  .hint {
    font-size: 0.78rem;
    opacity: 0.8;
    background: #1c1c22;
    padding: 0.5rem 0.65rem;
    border-radius: 6px;
    margin: 0.2rem 0 0;
  }

  .hint code {
    background: rgba(255, 255, 255, 0.1);
    padding: 0.1rem 0.3rem;
    border-radius: 4px;
  }

  .strobe-warning {
    background: rgba(234, 179, 8, 0.14);
    color: #fde68a;
    opacity: 1;
  }

  @property --funky-angle {
    syntax: "<angle>";
    inherits: false;
    initial-value: 0deg;
  }

  .funky-block {
    position: relative;
    border-top: none;
    border-radius: 12px;
    padding: 1rem;
    margin-top: 0.2rem;
    background: linear-gradient(
      145deg,
      rgba(168, 85, 247, 0.14),
      rgba(236, 72, 153, 0.1),
      rgba(234, 179, 8, 0.1)
    );
  }

  .funky-block::before {
    content: "";
    position: absolute;
    inset: 0;
    border-radius: 12px;
    padding: 1.5px;
    background: conic-gradient(from var(--funky-angle, 0deg), #a855f7, #ec4899, #eab308, #22d3ee, #a855f7);
    -webkit-mask:
      linear-gradient(#fff 0 0) content-box,
      linear-gradient(#fff 0 0);
    mask:
      linear-gradient(#fff 0 0) content-box,
      linear-gradient(#fff 0 0);
    -webkit-mask-composite: xor;
    mask-composite: exclude;
    animation: funky-border-spin 6s linear infinite;
    pointer-events: none;
  }

  @keyframes funky-border-spin {
    to {
      --funky-angle: 360deg;
    }
  }

  .funky-title {
    background: linear-gradient(90deg, #a855f7, #ec4899, #eab308, #22d3ee, #a855f7);
    background-size: 200% auto;
    -webkit-background-clip: text;
    background-clip: text;
    color: transparent;
    animation: funky-text-shine 5s linear infinite;
    width: fit-content;
  }

  @keyframes funky-text-shine {
    to {
      background-position: -200% center;
    }
  }
</style>

<script lang="ts">
  import { onDestroy, onMount } from "svelte";
  import { playerStore } from "../stores/playerStore.svelte";
  import { paletteStore } from "../stores/paletteStore.svelte";
  import { appearanceStore } from "../stores/appearanceStore.svelte";

  onMount(() => {
    void playerStore.init();
    void appearanceStore.init();
  });

  onDestroy(() => {
    playerStore.dispose();
    appearanceStore.dispose();
  });

  let albumArtUrl = $derived(playerStore.raw?.item?.album.images[0]?.url ?? null);
  $effect(() => {
    void paletteStore.syncForUrl(albumArtUrl);
  });

  // Spotify's audio-features/audio-analysis endpoints (real tempo/beat data)
  // are restricted to apps with extended API access, which a personal-use
  // Client ID like this one doesn't get — so there's no real beat to follow.
  // Instead, each track gets a stable *pseudo*-BPM derived from a hash of its
  // id (falling back to uri/name for local files with no id), landing
  // somewhere in a plausible "dance" range. It's not synced to the actual
  // audio, but it's consistent for a given song rather than one flat global
  // tempo, which is what actually sells the "in time with the music" feel.
  function pseudoBpmFor(seed: string): number {
    let hash = 0;
    for (let i = 0; i < seed.length; i++) {
      hash = (hash * 31 + seed.charCodeAt(i)) | 0;
    }
    return 96 + (Math.abs(hash) % 49); // 96-144 BPM
  }

  let trackKey = $derived(
    playerStore.raw?.item?.id ?? playerStore.raw?.item?.uri ?? playerStore.raw?.item?.name ?? "idle",
  );
  let bpm = $derived(pseudoBpmFor(trackKey));
  let beatMs = $derived(60000 / bpm);
  // One full pulse cycle spans a 4-beat bar, with a bigger flash on the
  // downbeat (see the funky-pulse keyframes) — a plain 1-beat pulse read as
  // a metronome, not a nightclub.
  let barMs = $derived(beatMs * 4);

  let active = $derived(playerStore.isPlaying);

  // Anchors the CSS animation's phase to the track's actual playback
  // position, but only recomputed when the track changes or playback
  // (re)starts — not continuously, or the constantly-ticking progress would
  // fight the animation's own timing and it'd never settle into a groove.
  let phaseDelayMs = $state(0);
  let lastAnchorKey = "";
  $effect(() => {
    const key = `${trackKey}:${active}`;
    if (active && key !== lastAnchorKey) {
      lastAnchorKey = key;
      phaseDelayMs = -((playerStore.progressMs ?? 0) % barMs);
    }
  });

  let colorSource = $derived(appearanceStore.settings.funky_mode_color_source);
  let palette = $derived(paletteStore.current);

  function randomHue(): string {
    const hue = Math.floor(Math.random() * 360);
    return `hsl(${hue}, 90%, 60%)`;
  }

  // "Solid" mode has just the one user-picked color, so the second keyframe
  // stop (the big downbeat flash) uses a lightened version of it instead —
  // same trick "cover" mode gets for free from the palette's dominant color,
  // just derived by hand since there's no second color to pull from here.
  function lighten(hex: string, amount: number): string {
    const clean = hex.replace("#", "");
    const full = clean.length === 3 ? clean.split("").map((c) => c + c).join("") : clean.padEnd(6, "0").slice(0, 6);
    const r = parseInt(full.slice(0, 2), 16);
    const g = parseInt(full.slice(2, 4), 16);
    const b = parseInt(full.slice(4, 6), 16);
    const mix = (c: number) => Math.round(c + (255 - c) * amount);
    return `rgb(${mix(r)}, ${mix(g)}, ${mix(b)})`;
  }

  // "Random" mode flips to a brand new pair of random colors every beat —
  // driven by a JS timer since CSS alone can't pick a random value per
  // iteration. "Cover" mode needs none of this: it just rides the palette's
  // own accent/dominant colors through the same CSS pulse animation, so it
  // stays a cheap pure-CSS effect.
  let randomPrimary = $state(randomHue());
  let randomSecondary = $state(randomHue());
  let randomTimer: ReturnType<typeof setInterval> | null = null;

  $effect(() => {
    if (randomTimer) {
      clearInterval(randomTimer);
      randomTimer = null;
    }
    if (colorSource === "random" && active) {
      randomPrimary = randomHue();
      randomSecondary = randomHue();
      randomTimer = setInterval(() => {
        randomPrimary = randomHue();
        randomSecondary = randomHue();
      }, beatMs);
    }
  });

  onDestroy(() => {
    if (randomTimer) clearInterval(randomTimer);
  });

  let customColor = $derived(appearanceStore.settings.funky_mode_custom_color);

  let glowColor = $derived(
    colorSource === "random"
      ? randomPrimary
      : colorSource === "solid"
        ? customColor
        : (palette?.accent ?? "#1db954"),
  );
  let glowColor2 = $derived(
    colorSource === "random"
      ? randomSecondary
      : colorSource === "solid"
        ? lighten(customColor, 0.45)
        : (palette?.dominant ?? "#1db954"),
  );
</script>

<div
  class="funky-border"
  class:active
  style={`--funky-color: ${glowColor}; --funky-color-2: ${glowColor2}; --funky-bar: ${barMs}ms; --funky-delay: ${phaseDelayMs}ms;`}
></div>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
  }

  :global(#app) {
    width: 100%;
    height: 100%;
  }

  .funky-border {
    position: fixed;
    inset: 0;
    pointer-events: none;
    opacity: 0;
    transition: opacity 0.5s ease;
  }

  .funky-border.active {
    opacity: 1;
    animation: funky-pulse var(--funky-bar) ease-in-out infinite;
    animation-delay: var(--funky-delay);
  }

  /* One bar = 4 beats. Beats 1-3 breathe softly, beat 4 (75%) is the big
     downbeat flash — a flat every-beat pulse reads as a metronome, this
     reads as a nightclub. */
  @keyframes funky-pulse {
    0%,
    100% {
      box-shadow:
        inset 0 0 40px 6px var(--funky-color),
        inset 0 0 90px 24px transparent;
    }
    12.5% {
      box-shadow:
        inset 0 0 16px 2px transparent,
        inset 0 0 50px 10px transparent;
    }
    25% {
      box-shadow:
        inset 0 0 55px 10px var(--funky-color),
        inset 0 0 110px 30px transparent;
    }
    37.5% {
      box-shadow:
        inset 0 0 16px 2px transparent,
        inset 0 0 50px 10px transparent;
    }
    50% {
      box-shadow:
        inset 0 0 55px 10px var(--funky-color),
        inset 0 0 110px 30px transparent;
    }
    62.5% {
      box-shadow:
        inset 0 0 16px 2px transparent,
        inset 0 0 50px 10px transparent;
    }
    75% {
      box-shadow:
        inset 0 0 130px 28px var(--funky-color-2),
        inset 0 0 240px 80px var(--funky-color);
    }
    87.5% {
      box-shadow:
        inset 0 0 16px 2px transparent,
        inset 0 0 50px 10px transparent;
    }
  }
</style>

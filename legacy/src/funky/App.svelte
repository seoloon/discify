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
  // User-controlled tempo multiplier, independent of the track's own
  // pseudo-BPM — lets "vitesse" speed up or slow down the pulse without
  // needing a different song.
  let speed = $derived(appearanceStore.settings.funky_mode_speed);
  let beatMs = $derived(60000 / bpm / speed);
  // One full pulse cycle spans a 4-beat bar, with a bigger flash on the
  // downbeat (see the funky-pulse keyframes) — a plain 1-beat pulse read as
  // a metronome, not a nightclub.
  let barMs = $derived(beatMs * 4);

  let intensity = $derived(appearanceStore.settings.funky_mode_intensity);
  let beatEmphasisEnabled = $derived(appearanceStore.settings.funky_mode_beat_emphasis_enabled);
  // Forced to 1 (no extra scaling) while the toggle is off, regardless of the
  // slider's stored value — same effect as "beat_emphasis: 100%" but without
  // touching the setting the slider will show again once re-enabled.
  let beatEmphasis = $derived(beatEmphasisEnabled ? appearanceStore.settings.funky_mode_beat_emphasis : 1);
  let strobe = $derived(appearanceStore.settings.funky_mode_strobe);
  let burnEyes = $derived(appearanceStore.settings.funky_mode_burn_eyes);

  // Fixed rigs for the "Brûle mes yeux" extra layer — laser beams pivoting
  // from a handful of anchor points, and spotlight cones drifting around the
  // screen. Durations are authored at 1x speed and divided by the speed
  // slider at render time; `which` alternates the two picks so beams/lights
  // don't all flash the exact same color at once.
  const LASERS = [
    { id: 0, originX: 50, originY: 50, duration: 6, delay: 0, which: "a" },
    { id: 1, originX: 50, originY: 50, duration: 9, delay: -3, which: "b" },
    { id: 2, originX: 15, originY: 85, duration: 7.5, delay: -1.5, which: "a" },
    { id: 3, originX: 85, originY: 15, duration: 8.5, delay: -4, which: "b" },
  ] as const;
  const SPOTLIGHTS = [
    { id: 0, duration: 16, delay: 0, which: "a" },
    { id: 1, duration: 21, delay: -8, which: "b" },
    { id: 2, duration: 13, delay: -4, which: "a" },
  ] as const;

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

  // The 75% (beat 4) keyframe stop reuses the exact same base sizes as the
  // other "on" beats, just multiplied by --funky-beat-emphasis — so at 1x
  // (i.e. the toggle off) it renders pixel-for-pixel identical to beats 1-3,
  // no lingering asymmetry. What otherwise made beat 4 visually distinct even
  // at 1x (a second color instead of the other beats' transparent secondary
  // layer) is gated through these two colors instead of baked into the
  // keyframes, so disabling the toggle really does erase every trace of it.
  let beatColor = $derived(beatEmphasisEnabled ? glowColor2 : glowColor);
  let beatSecondary = $derived(beatEmphasisEnabled ? glowColor : "transparent");
</script>

<div
  class="funky-border"
  class:active
  class:strobe
  style={`--funky-color: ${glowColor}; --funky-bar: ${barMs}ms; --funky-delay: ${phaseDelayMs}ms; --funky-intensity: ${intensity}; --funky-beat-emphasis: ${beatEmphasis}; --funky-beat-color: ${beatColor}; --funky-beat-secondary: ${beatSecondary};`}
></div>

{#if burnEyes && active}
  <div class="burn-eyes" style={`--funky-intensity: ${intensity};`}>
    {#each LASERS as laser (laser.id)}
      <div
        class="laser"
        style={`--laser-color: ${laser.which === "a" ? glowColor : glowColor2}; top: ${laser.originY}%; left: ${laser.originX}%; animation-duration: ${laser.duration / speed}s; animation-delay: ${laser.delay / speed}s;`}
      ></div>
    {/each}
    {#each SPOTLIGHTS as spot (spot.id)}
      <div
        class="spotlight"
        style={`--spot-color: ${spot.which === "a" ? glowColor : glowColor2}; animation-duration: ${spot.duration / speed}s; animation-delay: ${spot.delay / speed}s;`}
      ></div>
    {/each}
  </div>
{/if}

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

  /* Strobe gets its own keyframes, not just a stepped version of the smooth
     pulse — reusing funky-pulse's modest "breathing" sizes with stepped
     timing still alternated between two dim, close-together levels, which
     didn't read as a strobe hit. This one is genuinely binary (a much
     bigger flash, then nothing) and stepped so it snaps instead of fading. */
  .funky-border.active.strobe {
    animation-name: funky-strobe;
    animation-timing-function: steps(8, jump-start);
  }

  /* One bar = 4 beats. Beats 1-3 breathe softly, beat 4 (75%) is the big
     downbeat flash — a flat every-beat pulse reads as a metronome, this
     reads as a nightclub. Every size scales with --funky-intensity; the
     downbeat flash (75%) additionally scales with --funky-beat-emphasis on
     top of that, and reuses beats 1-3's own base sizes/colors so it becomes
     genuinely indistinguishable from them when that's 1 (toggle off) —
     see --funky-beat-color/--funky-beat-secondary above. */
  @keyframes funky-pulse {
    0%,
    100% {
      box-shadow:
        inset 0 0 calc(40px * var(--funky-intensity)) calc(6px * var(--funky-intensity)) var(--funky-color),
        inset 0 0 calc(90px * var(--funky-intensity)) calc(24px * var(--funky-intensity)) transparent;
    }
    12.5% {
      box-shadow:
        inset 0 0 calc(16px * var(--funky-intensity)) calc(2px * var(--funky-intensity)) transparent,
        inset 0 0 calc(50px * var(--funky-intensity)) calc(10px * var(--funky-intensity)) transparent;
    }
    25% {
      box-shadow:
        inset 0 0 calc(55px * var(--funky-intensity)) calc(10px * var(--funky-intensity)) var(--funky-color),
        inset 0 0 calc(110px * var(--funky-intensity)) calc(30px * var(--funky-intensity)) transparent;
    }
    37.5% {
      box-shadow:
        inset 0 0 calc(16px * var(--funky-intensity)) calc(2px * var(--funky-intensity)) transparent,
        inset 0 0 calc(50px * var(--funky-intensity)) calc(10px * var(--funky-intensity)) transparent;
    }
    50% {
      box-shadow:
        inset 0 0 calc(55px * var(--funky-intensity)) calc(10px * var(--funky-intensity)) var(--funky-color),
        inset 0 0 calc(110px * var(--funky-intensity)) calc(30px * var(--funky-intensity)) transparent;
    }
    62.5% {
      box-shadow:
        inset 0 0 calc(16px * var(--funky-intensity)) calc(2px * var(--funky-intensity)) transparent,
        inset 0 0 calc(50px * var(--funky-intensity)) calc(10px * var(--funky-intensity)) transparent;
    }
    75% {
      box-shadow:
        inset 0 0 calc(55px * var(--funky-intensity) * var(--funky-beat-emphasis))
          calc(10px * var(--funky-intensity) * var(--funky-beat-emphasis)) var(--funky-beat-color),
        inset 0 0 calc(110px * var(--funky-intensity) * var(--funky-beat-emphasis))
          calc(30px * var(--funky-intensity) * var(--funky-beat-emphasis)) var(--funky-beat-secondary);
    }
    87.5% {
      box-shadow:
        inset 0 0 calc(16px * var(--funky-intensity)) calc(2px * var(--funky-intensity)) transparent,
        inset 0 0 calc(50px * var(--funky-intensity)) calc(10px * var(--funky-intensity)) transparent;
    }
  }

  /* True on/off strobe: a large, hard flash right on each beat that cuts to
     nothing almost immediately, instead of pulse's soft breathing between
     two nearby brightness levels. The flash sizes are deliberately much
     bigger than the smooth pulse's — a strobe needs to hit, not glow. */
  @keyframes funky-strobe {
    0%,
    25%,
    50%,
    100% {
      box-shadow:
        inset 0 0 calc(180px * var(--funky-intensity)) calc(60px * var(--funky-intensity)) var(--funky-color),
        inset 0 0 calc(360px * var(--funky-intensity)) calc(140px * var(--funky-intensity)) var(--funky-color);
    }
    6%,
    31%,
    56%,
    81% {
      box-shadow: none;
    }
    75% {
      box-shadow:
        inset 0 0 calc(180px * var(--funky-intensity) * var(--funky-beat-emphasis))
          calc(60px * var(--funky-intensity) * var(--funky-beat-emphasis)) var(--funky-beat-color),
        inset 0 0 calc(360px * var(--funky-intensity) * var(--funky-beat-emphasis))
          calc(140px * var(--funky-intensity) * var(--funky-beat-emphasis)) var(--funky-color);
    }
  }

  .burn-eyes {
    position: fixed;
    inset: 0;
    overflow: hidden;
    pointer-events: none;
  }

  /* A long, thin gradient bar rotating around its own anchor point (set via
     top/left on the element itself) — reads as a laser sweeping the room.
     `screen` blending lets overlapping beams/spotlights add up like real
     light instead of just stacking flat colors on top of each other.
     Deliberately not scaled by --funky-intensity (unlike .spotlight below) —
     a laser is a thin, sharp line; it doesn't get "more intense" so much as
     just thicker/blurrier, which reads as a rendering artifact rather than
     more impact. */
  .laser {
    position: absolute;
    width: 250vmax;
    height: 4px;
    transform-origin: 0 50%;
    background: linear-gradient(90deg, var(--laser-color) 0%, transparent 65%);
    filter: drop-shadow(0 0 6px var(--laser-color)) drop-shadow(0 0 18px var(--laser-color));
    opacity: 0.8;
    mix-blend-mode: screen;
    animation-name: laser-sweep;
    animation-timing-function: linear;
    animation-iteration-count: infinite;
  }

  @keyframes laser-sweep {
    from {
      transform: rotate(0deg);
    }
    to {
      transform: rotate(360deg);
    }
  }

  /* A soft, blurred glow that drifts around the screen like a moving
     projector cone. */
  .spotlight {
    position: absolute;
    top: 50%;
    left: 50%;
    width: calc(55vmax * var(--funky-intensity, 1));
    height: calc(55vmax * var(--funky-intensity, 1));
    border-radius: 50%;
    background: radial-gradient(circle, var(--spot-color) 0%, transparent 62%);
    filter: blur(4px);
    opacity: calc(0.32 * var(--funky-intensity, 1));
    mix-blend-mode: screen;
    animation-name: spotlight-drift;
    animation-timing-function: ease-in-out;
    animation-iteration-count: infinite;
  }

  /* Centering (translate -50%/-50%, relative to the element's own size) is
     combined with the drift offset in the same transform so the spotlight
     stays centered on its drift path regardless of how --funky-intensity
     scales its width/height above. */
  @keyframes spotlight-drift {
    0% {
      transform: translate(-50%, -50%) translate(-38vw, -28vh) scale(0.8);
    }
    25% {
      transform: translate(-50%, -50%) translate(34vw, -22vh) scale(1.15);
    }
    50% {
      transform: translate(-50%, -50%) translate(28vw, 30vh) scale(0.85);
    }
    75% {
      transform: translate(-50%, -50%) translate(-32vw, 24vh) scale(1.2);
    }
    100% {
      transform: translate(-50%, -50%) translate(-38vw, -28vh) scale(0.8);
    }
  }
</style>

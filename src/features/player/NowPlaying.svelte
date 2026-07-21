<script lang="ts">
  import { playerStore } from "../../stores/playerStore.svelte";
  import { windowStore } from "../../stores/windowStore.svelte";
  import { presetStore } from "../../stores/presetStore.svelte";
  import { formatDuration } from "./format";
  import { marqueeClip } from "./marquee";

  let track = $derived(playerStore.raw?.item ?? null);
  let artistNames = $derived(track?.artists.map((a) => a.name).join(", ") ?? "");
  let albumArt = $derived(track?.album.images[0]?.url ?? null);
  let duration = $derived(track?.duration_ms ?? 0);
  let progress = $derived(playerStore.progressMs);
  let progressPercent = $derived(duration > 0 ? Math.min(100, (progress / duration) * 100) : 0);
  let dragRegion = $derived(windowStore.locked ? undefined : "");
  let theme = $derived(presetStore.activeTheme);
  let visibility = $derived(theme.visibility);
  let effects = $derived(theme.effects);
</script>

<div class="now-playing" data-orientation={theme.layout.orientation} data-art-position={theme.layout.artPosition}>
  {#if visibility.albumArt}
    <div class="art" class:glow={effects.albumGlow} class:vinyl={effects.vinylMode && playerStore.status === "playing"}>
      {#if albumArt}
        <img src={albumArt} alt="" />
      {:else}
        <div class="art-placeholder"></div>
      {/if}
    </div>
  {/if}
  <div class="info" data-tauri-drag-region={dragRegion}>
    {#if visibility.title}
      <div class="clip title" class:marquee-enabled={effects.marquee} use:marqueeClip>
        <span data-tauri-drag-region={dragRegion}>{track?.name ?? ""}</span>
      </div>
    {/if}
    {#if visibility.artist}
      <div class="clip artist" class:marquee-enabled={effects.marquee} use:marqueeClip>
        <span data-tauri-drag-region={dragRegion}>{artistNames}</span>
      </div>
    {/if}
    {#if visibility.album}
      <p class="album" data-tauri-drag-region={dragRegion}>{track?.album.name ?? ""}</p>
    {/if}
    {#if visibility.progressBar}
      <div class="progress-track" class:glow={effects.progressGlow}>
        <div class="progress-fill" style={`width: ${progressPercent}%`}></div>
      </div>
    {/if}
    {#if visibility.times}
      <div class="times">
        <span>{formatDuration(progress)}</span>
        <span>{formatDuration(duration)}</span>
      </div>
    {/if}
  </div>
</div>

<style>
  .now-playing {
    display: flex;
    gap: var(--discify-spacing, 10px);
    align-items: center;
    min-width: 0;
  }

  .now-playing[data-orientation="vertical"] {
    flex-direction: column;
    align-items: stretch;
  }

  .now-playing[data-orientation="vertical"][data-art-position="top"] {
    align-items: center;
    text-align: center;
  }

  .now-playing[data-art-position="right"] {
    flex-direction: row-reverse;
  }

  .art {
    width: var(--discify-art-size, 48px);
    height: var(--discify-art-size, 48px);
    flex-shrink: 0;
    border-radius: calc(var(--discify-radius, 12px) * 0.5);
    overflow: hidden;
    transition:
      width 0.3s ease,
      height 0.3s ease,
      box-shadow 0.3s ease;
  }

  .art.glow {
    box-shadow: 0 0 calc(20px * var(--discify-anim-intensity, 0.6)) var(--discify-accent, #1db954);
  }

  .art.vinyl img {
    border-radius: 50%;
    animation: discify-spin calc(4s * var(--discify-anim-speed, 1)) linear infinite;
  }

  @media (prefers-reduced-motion: reduce) {
    .art.vinyl img {
      animation: none;
    }
  }

  @keyframes discify-spin {
    to {
      transform: rotate(360deg);
    }
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }

  .art-placeholder {
    width: 100%;
    height: 100%;
    background: rgba(255, 255, 255, 0.08);
  }

  .info {
    min-width: 0;
    flex: 1;
    display: flex;
    flex-direction: column;
    gap: 2px;
  }

  .clip {
    overflow: hidden;
    white-space: nowrap;
  }

  .clip span {
    display: inline-block;
    white-space: nowrap;
  }

  .clip:not(:global(.is-overflowing)) span {
    max-width: 100%;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .clip.marquee-enabled:global(.is-overflowing) span {
    animation: discify-marquee calc(6s * var(--discify-anim-speed, 1)) ease-in-out infinite;
  }

  @media (prefers-reduced-motion: reduce) {
    .clip:global(.is-overflowing) span {
      animation: none !important;
      text-overflow: ellipsis;
      max-width: 100%;
      overflow: hidden;
    }
  }

  @keyframes discify-marquee {
    0%,
    15% {
      transform: translateX(0);
    }
    45%,
    55% {
      transform: translateX(var(--marquee-shift, 0));
    }
    85%,
    100% {
      transform: translateX(0);
    }
  }

  .title {
    font-size: var(--discify-title-size, 0.85rem);
    font-weight: 600;
  }

  .artist,
  .album {
    font-size: var(--discify-artist-size, 0.75rem);
    color: var(--discify-text-secondary, inherit);
    opacity: 0.85;
    margin: 0;
  }

  .album {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .progress-track {
    margin-top: 4px;
    height: 3px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.15);
    overflow: visible;
  }

  .progress-fill {
    height: 100%;
    border-radius: 2px;
    background: var(--discify-accent, #1db954);
    transform-origin: left;
  }

  .progress-track.glow .progress-fill {
    box-shadow: 0 0 calc(8px * var(--discify-anim-intensity, 0.6)) var(--discify-accent, #1db954);
  }

  .times {
    display: flex;
    justify-content: space-between;
    font-size: 0.65rem;
    opacity: 0.6;
    margin-top: 2px;
  }
</style>

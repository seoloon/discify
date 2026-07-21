<script lang="ts">
  import { playerStore } from "../../stores/playerStore.svelte";
  import { appearanceStore } from "../../stores/appearanceStore.svelte";
  import { formatDuration } from "./format";
  import { marqueeClip } from "./marquee";

  let track = $derived(playerStore.raw?.item ?? null);
  let artistNames = $derived(track?.artists.map((a) => a.name).join(", ") ?? "");
  let albumArt = $derived(track?.album.images[0]?.url ?? null);
  let duration = $derived(track?.duration_ms ?? 0);
  let progress = $derived(playerStore.progressMs);
  let progressPercent = $derived(duration > 0 ? Math.min(100, (progress / duration) * 100) : 0);
  let layout = $derived(appearanceStore.layout);
  let appearance = $derived(appearanceStore.settings);
  let coverShape = $derived(appearance.cover_shape);
  let showArt = $derived(layout.showArt && coverShape !== "none");
</script>

{#if appearance.cover_blur && albumArt}
  <div class="blur-backdrop" style={`background-image: url(${albumArt})`}></div>
{/if}

<div class="now-playing" data-orientation={layout.orientation} data-art-position={layout.artPosition}>
  {#if showArt}
    <div
      class="art"
      class:glow={appearance.cover_glow}
      class:vinyl={coverShape === "vinyl"}
      class:canvas={coverShape === "canvas"}
      class:spinning={coverShape === "vinyl" && playerStore.status === "playing"}
      style={`--art-size: ${layout.artSize}px`}
    >
      {#if albumArt}
        <img src={albumArt} alt="" draggable="false" />
      {:else}
        <div class="art-placeholder"></div>
      {/if}
    </div>
  {/if}
  <div class="info">
    <div class="clip title" use:marqueeClip>
      <span>{track?.name ?? ""}</span>
    </div>
    <div class="clip artist" use:marqueeClip>
      <span>{artistNames}</span>
    </div>
    {#if layout.showAlbum}
      <p class="album">{track?.album.name ?? ""}</p>
    {/if}
    <div class="progress-track">
      <div class="progress-fill" style={`width: ${progressPercent}%`}></div>
    </div>
    {#if layout.showTimes}
      <div class="times">
        <span>{formatDuration(progress)}</span>
        <span>{formatDuration(duration)}</span>
      </div>
    {/if}
  </div>
</div>

<style>
  .blur-backdrop {
    position: absolute;
    inset: 0;
    background-size: cover;
    background-position: center;
    filter: blur(24px) brightness(0.6);
    transform: scale(1.2);
    z-index: -1;
  }

  .now-playing {
    display: flex;
    gap: 10px;
    align-items: center;
    min-width: 0;
    position: relative;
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
    width: var(--art-size, 48px);
    height: var(--art-size, 48px);
    flex-shrink: 0;
    border-radius: 4px;
    overflow: hidden;
    transition:
      width 0.25s ease,
      height 0.25s ease,
      box-shadow 0.25s ease,
      border-radius 0.25s ease;
  }

  .art.canvas {
    border-radius: 14px;
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.12);
  }

  .art.vinyl {
    border-radius: 50%;
  }

  .art.vinyl img {
    border-radius: 50%;
  }

  .art.spinning img {
    animation: discify-spin 4s linear infinite;
  }

  @media (prefers-reduced-motion: reduce) {
    .art.spinning img {
      animation: none;
    }
  }

  @keyframes discify-spin {
    to {
      transform: rotate(360deg);
    }
  }

  .art.glow {
    box-shadow: var(--discify-cover-glow, none);
  }

  .art img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
    /* Images are natively draggable in Chromium/WebView2 by default, and
       that native drag-out gesture wins the mousedown race against
       Tauri's own drag handling — this is what produced the small
       "ghost" preview that looked cropped/stuck instead of moving the
       actual window. draggable="false" on the element handles most
       cases; -webkit-user-drag is the CSS-level belt-and-suspenders. */
    -webkit-user-drag: none;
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

  .clip:global(.is-overflowing) span {
    animation: discify-marquee 6s ease-in-out infinite;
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
    font-size: 0.85rem;
    font-weight: 600;
  }

  .artist,
  .album {
    font-size: 0.75rem;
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
    background: rgba(128, 128, 128, 0.25);
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    border-radius: 2px;
    background: var(--discify-accent, #1db954);
    transform-origin: left;
  }

  .times {
    display: flex;
    justify-content: space-between;
    font-size: 0.65rem;
    opacity: 0.6;
    margin-top: 2px;
  }
</style>

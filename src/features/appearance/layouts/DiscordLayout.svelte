<script lang="ts">
  import { playerStore } from "../../../stores/playerStore.svelte";
  import { formatDuration } from "../../player/format";
  import { marqueeClip } from "../../player/marquee";
  import AlbumArt from "../AlbumArt.svelte";
  import EqualizerBars from "../EqualizerBars.svelte";

  let track = $derived(playerStore.raw?.item ?? null);
  let artistNames = $derived(track?.artists.map((a) => a.name).join(", ") ?? "");
  let duration = $derived(track?.duration_ms ?? 0);
  let progress = $derived(playerStore.progressMs);
  let progressPercent = $derived(duration > 0 ? Math.min(100, (progress / duration) * 100) : 0);
</script>

<div class="discord">
  <div class="header">
    <span class="wordmark">Discify</span>
    <EqualizerBars active={playerStore.status === "playing"} count={4} height={13} />
  </div>
  <div class="body">
    <div class="active-indicator" aria-hidden="true"></div>
    <div class="art-col">
      <AlbumArt size={62} radius={12} />
      <span class="chrome-pill" aria-hidden="true"></span>
    </div>
    <div class="info">
      <div class="clip title" use:marqueeClip><span>{track?.name ?? ""}</span></div>
      <div class="clip artist" use:marqueeClip><span>{artistNames}</span></div>
      <div class="progress-row">
        <span class="time">{formatDuration(progress)}</span>
        <div class="progress-track">
          <div class="progress-fill" style={`width: ${progressPercent}%`}></div>
          <div class="progress-thumb" style={`left: ${progressPercent}%`}></div>
        </div>
        <span class="time">{formatDuration(duration)}</span>
      </div>
    </div>
  </div>
</div>

<style>
  .discord {
    display: flex;
    flex-direction: column;
    gap: 8px;
    height: 100%;
    background: #2b2d31;
    border-radius: 12px;
    padding: 10px 14px 10px 18px;
    box-sizing: border-box;
  }

  .header {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }

  .wordmark {
    font-family: "gg sans", "Poppins", "Nunito", "Segoe UI", sans-serif;
    font-weight: 800;
    font-size: 1.05rem;
    letter-spacing: -0.01em;
    color: #dbdee1;
  }

  .body {
    position: relative;
    display: flex;
    gap: 12px;
    flex: 1;
    min-height: 0;
  }

  /* Positioned against .body (the cover + text row) rather than the whole
     card, so it spans exactly the cover's height instead of drifting toward
     the header above whenever the header's own height changes. */
  .active-indicator {
    position: absolute;
    left: -12px;
    top: 0;
    bottom: 0;
    width: 4px;
    border-radius: 4px;
    background: #fff;
  }

  .art-col {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    flex-shrink: 0;
  }

  .chrome-pill {
    width: 34px;
    height: 4px;
    border-radius: 2px;
    background: #4a4d54;
  }

  .info {
    flex: 1;
    min-width: 0;
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 5px;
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
    font-size: 0.95rem;
    font-weight: 700;
    color: var(--discify-text-primary, #fff);
  }

  .artist {
    font-size: 0.8rem;
    color: var(--discify-text-secondary, inherit);
  }

  .progress-row {
    display: flex;
    align-items: center;
    gap: 8px;
    margin-top: 4px;
  }

  .time {
    font-size: 0.72rem;
    font-weight: 700;
    color: var(--discify-text-primary, #fff);
    flex-shrink: 0;
  }

  .progress-track {
    position: relative;
    flex: 1;
    height: 4px;
    border-radius: 2px;
    background: #4a5568;
  }

  .progress-fill {
    height: 100%;
    border-radius: 2px;
    background: var(--discify-accent, #e2a355);
  }

  .progress-thumb {
    position: absolute;
    top: 50%;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #fff;
    transform: translate(-50%, -50%);
    box-shadow: 0 1px 3px rgba(0, 0, 0, 0.4);
  }
</style>

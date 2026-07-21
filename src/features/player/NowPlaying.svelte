<script lang="ts">
  import { playerStore } from "../../stores/playerStore.svelte";
  import { windowStore } from "../../stores/windowStore.svelte";
  import { formatDuration } from "./format";

  let track = $derived(playerStore.raw?.item ?? null);
  let artistNames = $derived(track?.artists.map((a) => a.name).join(", ") ?? "");
  let albumArt = $derived(track?.album.images[0]?.url ?? null);
  let duration = $derived(track?.duration_ms ?? 0);
  let progress = $derived(playerStore.progressMs);
  let progressPercent = $derived(duration > 0 ? Math.min(100, (progress / duration) * 100) : 0);
  let dragRegion = $derived(windowStore.locked ? undefined : "");
</script>

<div class="now-playing">
  <div class="art">
    {#if albumArt}
      <img src={albumArt} alt="" />
    {:else}
      <div class="art-placeholder"></div>
    {/if}
  </div>
  <div class="info" data-tauri-drag-region={dragRegion}>
    <p class="title" data-tauri-drag-region={dragRegion} title={track?.name ?? ""}>{track?.name ?? ""}</p>
    <p class="artist" data-tauri-drag-region={dragRegion} title={artistNames}>{artistNames}</p>
    <div class="progress-track">
      <div class="progress-fill" style={`width: ${progressPercent}%`}></div>
    </div>
    <div class="times">
      <span>{formatDuration(progress)}</span>
      <span>{formatDuration(duration)}</span>
    </div>
  </div>
</div>

<style>
  .now-playing {
    display: flex;
    gap: 10px;
    align-items: center;
    min-width: 0;
  }

  .art {
    width: 48px;
    height: 48px;
    flex-shrink: 0;
    border-radius: 6px;
    overflow: hidden;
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

  .title,
  .artist {
    margin: 0;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }

  .title {
    font-size: 0.85rem;
    font-weight: 600;
  }

  .artist {
    font-size: 0.75rem;
    opacity: 0.7;
  }

  .progress-track {
    margin-top: 4px;
    height: 3px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.15);
    overflow: hidden;
  }

  .progress-fill {
    height: 100%;
    background: #1db954;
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

<script lang="ts">
  import { playerStore } from "../../../stores/playerStore.svelte";
  import { formatDuration } from "../../player/format";

  const BAR_WIDTH = 26;

  let track = $derived(playerStore.raw?.item ?? null);
  let artistNames = $derived(track?.artists.map((a) => a.name).join(", ") ?? "");
  let duration = $derived(track?.duration_ms ?? 0);
  let progress = $derived(playerStore.progressMs);
  let progressPercent = $derived(duration > 0 ? Math.min(1, progress / duration) : 0);
  let filled = $derived(Math.round(progressPercent * BAR_WIDTH));
  let asciiBar = $derived("#".repeat(filled) + "-".repeat(BAR_WIDTH - filled));
</script>

<div class="shell">
  <div class="titlebar">
    <span class="window-title">root@discify</span>
    <div class="window-controls" aria-hidden="true">
      <span class="ctrl">–</span>
      <span class="ctrl">▢</span>
      <span class="ctrl close">✕</span>
    </div>
  </div>
  <div class="body">
    <p class="line">
      <span class="prompt">root@discify&gt;</span><span class="cmd">./discify</span>
      <span class="flag"> --nowplaying</span>
    </p>
    <p class="line"><span class="key">Title:</span> {track?.name ?? ""}</p>
    <p class="line"><span class="key">Artist:</span> {artistNames}</p>
    <p class="line bar">[<span class="filled">{"#".repeat(filled)}</span><span class="empty">{"-".repeat(BAR_WIDTH - filled)}</span>]</p>
    <p class="line times">{formatDuration(progress)} - {formatDuration(duration)}</p>
  </div>
</div>

<style>
  .shell {
    display: flex;
    flex-direction: column;
    height: 100%;
    background: #1b1e26;
    border-radius: 10px;
    overflow: hidden;
    font-family: "Cascadia Code", "Consolas", "SFMono-Regular", Menlo, monospace;
  }

  .titlebar {
    display: flex;
    align-items: center;
    justify-content: center;
    position: relative;
    padding: 7px 10px;
    background: #23262f;
    flex-shrink: 0;
  }

  .window-title {
    font-size: 0.78rem;
    font-weight: 700;
    color: #e8e8ec;
  }

  .window-controls {
    position: absolute;
    right: 8px;
    top: 50%;
    transform: translateY(-50%);
    display: flex;
    gap: 6px;
    font-size: 0.6rem;
    color: #9a9aa5;
  }

  .ctrl {
    width: 15px;
    height: 15px;
    display: flex;
    align-items: center;
    justify-content: center;
  }

  .ctrl.close {
    background: #e0507a;
    border-radius: 50%;
    color: #fff;
  }

  .body {
    padding: 8px 12px;
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
    min-height: 0;
    overflow: hidden;
  }

  .line {
    margin: 0;
    font-size: 0.72rem;
    line-height: 1.35;
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    color: #f2f2f5;
  }

  .prompt {
    color: var(--discify-accent, #e2a355);
    font-weight: 700;
  }

  .cmd {
    color: #f0d0a8;
  }

  .flag {
    color: #8a8a95;
  }

  .key {
    color: #f2f2f5;
    font-weight: 700;
  }

  .bar {
    letter-spacing: -0.5px;
  }

  .filled {
    color: var(--discify-accent, #e2a355);
  }

  .empty {
    color: #5a5a66;
  }

  .times {
    font-weight: 700;
  }
</style>

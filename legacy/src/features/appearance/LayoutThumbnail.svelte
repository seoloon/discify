<script lang="ts">
  import type { LayoutDefinition } from "./layouts";

  let { layout }: { layout: LayoutDefinition } = $props();
</script>

<div class="thumb">
  {#if layout.id === "compact"}
    <div class="row">
      <span class="art"></span>
      <span class="lines">
        <span class="line long"></span>
        <span class="line short"></span>
      </span>
    </div>
  {:else if layout.id === "boxy"}
    <div class="row">
      <span class="art big"></span>
      <span class="lines stacked">
        <span class="box"></span>
        <span class="box"></span>
      </span>
    </div>
  {:else if layout.id === "gallery"}
    <div class="col">
      <span class="art wide"></span>
      <span class="line long"></span>
    </div>
  {:else if layout.id === "minimal"}
    <div class="pill">
      <span class="art tiny"></span>
      <span class="line short"></span>
    </div>
  {:else if layout.id === "macos"}
    <div class="window">
      <span class="titlebar">
        <span class="dot red"></span><span class="dot yellow"></span><span class="dot green"></span>
      </span>
      <span class="row inset">
        <span class="art"></span>
        <span class="lines"><span class="line long"></span><span class="line short"></span></span>
      </span>
    </div>
  {:else if layout.id === "shell"}
    <div class="window dark">
      <span class="titlebar dark"></span>
      <span class="prompt">&gt;_</span>
    </div>
  {:else if layout.id === "discord"}
    <div class="window">
      <span class="wordmark">Di</span>
      <span class="row inset">
        <span class="accent-bar"></span>
        <span class="art"></span>
        <span class="lines"><span class="line long"></span><span class="line short"></span></span>
      </span>
    </div>
  {/if}
</div>

<style>
  .thumb {
    width: 56px;
    height: 36px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #26262e;
    border-radius: 6px;
    box-sizing: border-box;
    padding: 4px;
  }

  .row {
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
  }

  .row.inset {
    padding: 3px 4px;
  }

  .accent-bar {
    width: 2px;
    align-self: stretch;
    background: #fff;
    border-radius: 1px;
    flex-shrink: 0;
  }

  .col {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 3px;
    width: 100%;
  }

  .art {
    width: 14px;
    height: 14px;
    border-radius: 3px;
    background: #6b6b78;
    flex-shrink: 0;
  }

  .art.big {
    width: 20px;
    height: 20px;
  }

  .art.wide {
    width: 30px;
    height: 16px;
    border-radius: 3px;
  }

  .art.tiny {
    aspect-ratio: 1;
    height: 100%;
    width: auto;
    border-radius: 50%;
  }

  .lines {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
    min-width: 0;
  }

  .lines.stacked {
    gap: 3px;
  }

  .box {
    height: 7px;
    border-radius: 2px;
    background: #4a4a54;
  }

  .line {
    display: block;
    height: 3px;
    border-radius: 2px;
    background: #6b6b78;
  }

  .line.long {
    width: 85%;
  }

  .line.short {
    width: 55%;
    opacity: 0.7;
  }

  .pill {
    display: flex;
    align-items: stretch;
    gap: 4px;
    width: 100%;
    height: 100%;
    background: #34343e;
    border-radius: 999px;
    padding: 0 8px 0 0;
  }

  .pill .line {
    align-self: center;
  }

  .window {
    width: 100%;
    height: 100%;
    display: flex;
    flex-direction: column;
    border-radius: 4px;
    overflow: hidden;
    background: #34343e;
  }

  .window.dark {
    background: #1b1e26;
  }

  .titlebar {
    display: flex;
    gap: 2px;
    padding: 2px 3px;
    background: #3d3d47;
  }

  .titlebar.dark {
    background: #23262f;
  }

  .dot {
    width: 4px;
    height: 4px;
    border-radius: 50%;
  }

  .dot.red {
    background: #ff5f57;
  }

  .dot.yellow {
    background: #febc2e;
  }

  .dot.green {
    background: #28c840;
  }

  .prompt {
    flex: 1;
    display: flex;
    align-items: center;
    justify-content: center;
    color: #e2a355;
    font-family: monospace;
    font-size: 0.6rem;
  }

  .wordmark {
    font-size: 0.55rem;
    font-weight: 800;
    color: #dbdee1;
    padding: 2px 4px 0;
  }
</style>

<script lang="ts">
  let { shape }: { shape: "square" | "canvas" | "vinyl" | "none" } = $props();
</script>

<div class="shape-thumb">
  {#if shape !== "none"}
    <div class="inner" class:square={shape === "square"} class:canvas={shape === "canvas"} class:vinyl={shape === "vinyl"}></div>
  {:else}
    <span class="x">✕</span>
  {/if}
</div>

<style>
  .shape-thumb {
    width: 32px;
    height: 32px;
    display: flex;
    align-items: center;
    justify-content: center;
    background: #26262e;
    border-radius: 6px;
  }

  .inner {
    width: 20px;
    height: 20px;
    background: #6b6b78;
  }

  .inner.square {
    border-radius: 3px;
  }

  .inner.canvas {
    border-radius: 8px;
  }

  .inner.vinyl {
    border-radius: 50%;
  }

  .x {
    color: #6b6b78;
    font-size: 14px;
  }
</style>

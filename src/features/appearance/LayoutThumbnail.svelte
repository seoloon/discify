<script lang="ts">
  import type { LayoutDefinition } from "./layouts";

  let { layout }: { layout: LayoutDefinition } = $props();
</script>

<div class="thumb" class:vertical={layout.orientation === "vertical"} class:reverse={layout.artPosition === "right"}>
  {#if layout.showArt}
    <div class="thumb-art"></div>
  {/if}
  <div class="thumb-lines">
    <span class="line long"></span>
    <span class="line short"></span>
    {#if layout.showControls}<span class="line tiny"></span>{/if}
  </div>
</div>

<style>
  .thumb {
    display: flex;
    align-items: center;
    gap: 4px;
    width: 56px;
    height: 32px;
    padding: 4px;
    background: #26262e;
    border-radius: 6px;
    box-sizing: border-box;
  }

  .thumb.vertical {
    flex-direction: column;
    height: 46px;
    justify-content: center;
  }

  .thumb.reverse {
    flex-direction: row-reverse;
  }

  .thumb-art {
    width: 16px;
    height: 16px;
    border-radius: 3px;
    background: #6b6b78;
    flex-shrink: 0;
  }

  .thumb.vertical .thumb-art {
    width: 34px;
    height: 20px;
  }

  .thumb-lines {
    display: flex;
    flex-direction: column;
    gap: 3px;
    flex: 1;
    min-width: 0;
    width: 100%;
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

  .line.tiny {
    width: 35%;
    opacity: 0.5;
  }
</style>

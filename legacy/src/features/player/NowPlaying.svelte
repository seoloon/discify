<script lang="ts">
  import { appearanceStore } from "../../stores/appearanceStore.svelte";
  import BlurBackdrop from "../appearance/BlurBackdrop.svelte";
  import CompactLayout from "../appearance/layouts/CompactLayout.svelte";
  import BoxyLayout from "../appearance/layouts/BoxyLayout.svelte";
  import GalleryLayout from "../appearance/layouts/GalleryLayout.svelte";
  import MinimalLayout from "../appearance/layouts/MinimalLayout.svelte";
  import MacosLayout from "../appearance/layouts/MacosLayout.svelte";
  import ShellLayout from "../appearance/layouts/ShellLayout.svelte";
  import DiscordLayout from "../appearance/layouts/DiscordLayout.svelte";

  let layoutId = $derived(appearanceStore.settings.player_layout);
  // Discord's own card has a left margin and a border-radius that don't
  // match the widget's outer bounds — this shared, widget-sized backdrop
  // would show through in that gap and at the mismatched corners instead of
  // being clipped to the card. DiscordLayout renders its own instance,
  // clipped to its actual shape, instead.
  let rendersOwnBlurBackdrop = $derived(layoutId === "discord");
</script>

{#if !rendersOwnBlurBackdrop}
  <BlurBackdrop />
{/if}

<div class="now-playing">
  {#if layoutId === "boxy"}
    <BoxyLayout />
  {:else if layoutId === "gallery"}
    <GalleryLayout />
  {:else if layoutId === "minimal"}
    <MinimalLayout />
  {:else if layoutId === "macos"}
    <MacosLayout />
  {:else if layoutId === "shell"}
    <ShellLayout />
  {:else if layoutId === "discord"}
    <DiscordLayout />
  {:else}
    <CompactLayout />
  {/if}
</div>

<style>
  .now-playing {
    position: relative;
    z-index: 1;
    flex: 1;
    min-height: 0;
  }
</style>

<script lang="ts">
  import SettingsShell from "../features/settings/SettingsShell.svelte";
</script>

<SettingsShell />

<style>
  :global(html),
  :global(body) {
    margin: 0;
    height: 100%;
    font-family: system-ui, sans-serif;
    background: #0d0d11;
    color: #f2f2f5;
    overflow: hidden;
  }

  :global(#app) {
    height: 100%;
  }
</style>

<script lang="ts">
  import AuthPanel from "../features/auth/AuthPanel.svelte";
  import WindowBehaviorPanel from "../features/widget/WindowBehaviorPanel.svelte";
  import PresetsPanel from "../features/presets/PresetsPanel.svelte";
  import ThemeEditor from "../features/theme/ThemeEditor.svelte";
</script>

<main class="settings">
  <h1>Discify — Paramètres</h1>
  <AuthPanel />
  <WindowBehaviorPanel />
  <PresetsPanel />
  <ThemeEditor />
</main>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    font-family: system-ui, sans-serif;
    color: #1a1a1a;
  }

  .settings {
    padding: 24px;
    max-width: 640px;
    display: flex;
    flex-direction: column;
    gap: 1.5rem;
  }

  h1 {
    font-size: 1.3rem;
    margin: 0;
  }
</style>

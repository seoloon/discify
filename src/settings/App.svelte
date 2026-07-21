<script lang="ts">
  import AuthPanel from "../features/auth/AuthPanel.svelte";
  import WindowBehaviorPanel from "../features/widget/WindowBehaviorPanel.svelte";
  import CustomizationPanel from "../features/appearance/CustomizationPanel.svelte";
</script>

<main class="settings">
  <h1>Discify — Paramètres</h1>
  <AuthPanel />
  <CustomizationPanel />
  <WindowBehaviorPanel />
</main>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    font-family: system-ui, sans-serif;
    background: #0d0d11;
    color: #f2f2f5;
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

<script lang="ts">
  import AuthPanel from "../features/auth/AuthPanel.svelte";
  import WindowBehaviorPanel from "../features/widget/WindowBehaviorPanel.svelte";
</script>

<main class="settings">
  <h1>Discify — Paramètres</h1>
  <AuthPanel />
  <WindowBehaviorPanel />
  <p class="todo">Presets et thèmes arrivent en phase 6.</p>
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

  .todo {
    font-size: 0.85rem;
    opacity: 0.5;
  }
</style>

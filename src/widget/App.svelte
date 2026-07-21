<script lang="ts">
  // Placeholder shell for Phase 2. Real playback UI lands in Phase 4/5/6.
</script>

<main class="widget" data-tauri-drag-region>
  <p data-tauri-drag-region>Discify</p>
  <p class="hint" data-tauri-drag-region>En attente de connexion Spotify…</p>
</main>

<style>
  :global(html),
  :global(body) {
    margin: 0;
    background: transparent;
    overflow: hidden;
  }

  .widget {
    font-family: system-ui, sans-serif;
    color: #fff;
    background: rgba(20, 20, 24, 0.75);
    border-radius: 12px;
    padding: 12px 16px;
    -webkit-user-select: none;
    user-select: none;
  }

  .hint {
    opacity: 0.6;
    font-size: 0.85rem;
  }
</style>

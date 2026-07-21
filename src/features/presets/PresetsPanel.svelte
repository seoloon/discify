<script lang="ts">
  import { onMount } from "svelte";
  import { presetStore } from "../../stores/presetStore.svelte";

  onMount(() => {
    void presetStore.init();
  });

  let newName = $state("");
  let renamingId = $state<string | null>(null);
  let renameValue = $state("");
  let importText = $state("");
  let feedback = $state<string | null>(null);
  let feedbackError = $state(false);
  let feedbackTimer: ReturnType<typeof setTimeout> | undefined;

  function showFeedback(message: string, isError = false) {
    feedback = message;
    feedbackError = isError;
    clearTimeout(feedbackTimer);
    feedbackTimer = setTimeout(() => (feedback = null), 3500);
  }

  async function guarded(action: () => Promise<unknown>, successMessage: string) {
    try {
      await action();
      showFeedback(successMessage);
    } catch (e) {
      showFeedback(e instanceof Error ? e.message : String(e), true);
    }
  }

  function handleCreate() {
    if (!newName.trim()) return;
    void guarded(async () => {
      await presetStore.createFromTheme(newName, structuredClone(presetStore.activeTheme));
      newName = "";
    }, "Preset créé.");
  }

  function handleDuplicate(id: string, name: string) {
    void guarded(() => presetStore.duplicate(id, `${name} (copie)`), "Preset dupliqué.");
  }

  function startRename(id: string, currentName: string) {
    renamingId = id;
    renameValue = currentName;
  }

  function confirmRename() {
    if (!renamingId) return;
    const id = renamingId;
    void guarded(async () => {
      await presetStore.rename(id, renameValue);
      renamingId = null;
    }, "Preset renommé.");
  }

  function handleDelete(id: string) {
    void guarded(() => presetStore.remove(id), "Preset supprimé.");
  }

  function handleExport(id: string) {
    void guarded(async () => {
      const json = presetStore.exportJson(id);
      await navigator.clipboard.writeText(json);
    }, "JSON copié dans le presse-papiers.");
  }

  function handleImport() {
    if (!importText.trim()) return;
    void guarded(async () => {
      await presetStore.importJson(importText);
      importText = "";
    }, "Preset importé.");
  }
</script>

<section class="panel">
  <h2>Presets</h2>

  <div class="grid">
    {#each presetStore.allPresets as preset (preset.id)}
      <div class="card" class:active={preset.id === presetStore.activeId}>
        <button class="select" onclick={() => presetStore.select(preset.id)}>
          <span
            class="swatch"
            style={`background: ${preset.theme.colors.background}; border: 2px solid ${preset.theme.colors.accent};`}
          ></span>
          {#if renamingId === preset.id}
            <!-- svelte-ignore a11y_click_events_have_key_events -->
            <!-- svelte-ignore a11y_no_static_element_interactions -->
            <span onclick={(e) => e.stopPropagation()}>
              <input
                class="rename-input"
                bind:value={renameValue}
                onkeydown={(e) => e.key === "Enter" && confirmRename()}
              />
            </span>
          {:else}
            <span class="name">{preset.name}</span>
          {/if}
        </button>
        <div class="card-actions">
          {#if renamingId === preset.id}
            <button class="link" onclick={confirmRename}>OK</button>
          {:else}
            <button class="link" onclick={() => handleDuplicate(preset.id, preset.name)}>Dupliquer</button>
            {#if !preset.builtin}
              <button class="link" onclick={() => startRename(preset.id, preset.name)}>Renommer</button>
              <button class="link danger" onclick={() => handleDelete(preset.id)}>Supprimer</button>
            {/if}
            <button class="link" onclick={() => handleExport(preset.id)}>Exporter</button>
          {/if}
        </div>
      </div>
    {/each}
  </div>

  <div class="row">
    <input class="text" placeholder="Nom du nouveau preset (à partir du thème actif)" bind:value={newName} />
    <button onclick={handleCreate} disabled={!newName.trim()}>Créer</button>
  </div>

  <details class="import">
    <summary>Importer un preset (coller le JSON)</summary>
    <textarea rows="4" bind:value={importText} placeholder="{'{'} &quot;id&quot;: ..., &quot;name&quot;: ... {'}'}"></textarea>
    <button onclick={handleImport} disabled={!importText.trim()}>Importer</button>
  </details>

  {#if feedback}
    <p class="feedback" class:error={feedbackError}>{feedback}</p>
  {/if}
</section>

<style>
  .panel {
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
  }

  h2 {
    margin: 0;
    font-size: 1.1rem;
  }

  .grid {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(150px, 1fr));
    gap: 0.5rem;
  }

  .card {
    border: 1px solid #ddd;
    border-radius: 8px;
    padding: 0.4rem;
    display: flex;
    flex-direction: column;
    gap: 0.3rem;
  }

  .card.active {
    border-color: #1db954;
    box-shadow: 0 0 0 1px #1db954;
  }

  .select {
    display: flex;
    align-items: center;
    gap: 0.4rem;
    background: none;
    border: none;
    cursor: pointer;
    padding: 0;
    text-align: left;
    font: inherit;
  }

  .swatch {
    width: 18px;
    height: 18px;
    border-radius: 5px;
    flex-shrink: 0;
  }

  .name {
    font-size: 0.85rem;
    overflow: hidden;
    text-overflow: ellipsis;
    white-space: nowrap;
  }

  .rename-input {
    font-size: 0.8rem;
    padding: 2px 4px;
    width: 100%;
  }

  .card-actions {
    display: flex;
    flex-wrap: wrap;
    gap: 0.4rem;
  }

  .link {
    background: none;
    border: none;
    color: #1db954;
    font-size: 0.7rem;
    padding: 0;
    cursor: pointer;
    text-decoration: underline;
  }

  .link.danger {
    color: #e22134;
  }

  .row {
    display: flex;
    gap: 0.5rem;
  }

  .text {
    flex: 1;
    padding: 0.4rem 0.6rem;
    border: 1px solid #ccc;
    border-radius: 6px;
    font-size: 0.85rem;
  }

  button {
    cursor: pointer;
    border-radius: 6px;
    border: 1px solid #ccc;
    background: #f4f4f4;
    padding: 0.4rem 0.8rem;
    font-size: 0.85rem;
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  .import {
    font-size: 0.85rem;
  }

  .import textarea {
    width: 100%;
    box-sizing: border-box;
    margin: 0.4rem 0;
    font-family: monospace;
    font-size: 0.75rem;
  }

  .feedback {
    font-size: 0.8rem;
    color: #1db954;
    margin: 0;
  }

  .feedback.error {
    color: #e22134;
  }
</style>

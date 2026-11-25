<script lang="ts">
  import { onMount } from "svelte";
  import { authStore } from "../../stores/authStore.svelte";
  import { openUrl } from "@tauri-apps/plugin-opener";

  let clientIdInput = $state("");
  let savingClientId = $state(false);
  let copied = $state(false);

  onMount(async () => {
    await authStore.init();
    clientIdInput = authStore.clientId;
  });

  async function handleSaveClientId() {
    savingClientId = true;
    try {
      await authStore.saveClientId(clientIdInput.trim());
    } finally {
      savingClientId = false;
    }
  }

  async function handleCopyRedirectUri() {
    await navigator.clipboard.writeText(authStore.redirectUri);
    copied = true;
    setTimeout(() => (copied = false), 1500);
  }

  function openDashboard() {
    void openUrl("https://developer.spotify.com/dashboard");
  }
</script>

<section class="panel">
  <h2>Compte Spotify</h2>

  {#if authStore.status === "connected"}
    <p class="status status-ok">Connecté à Spotify.</p>
    <button class="secondary" onclick={() => authStore.logout()}>Se déconnecter</button>
  {:else}
    <ol class="setup-steps">
      <li>
        Créez une application sur le
        <button class="link" onclick={openDashboard}>Spotify Developer Dashboard</button>
        (compte Spotify gratuit ou Premium).
      </li>
      <li>
        Dans les paramètres de l'application Spotify, ajoutez cette Redirect URI exactement :
        <div class="redirect-uri">
          <code>{authStore.redirectUri}</code>
          <button class="link" onclick={handleCopyRedirectUri}>{copied ? "Copié !" : "Copier"}</button>
        </div>
      </li>
      <li>
        Copiez le <strong>Client ID</strong> de votre application ici (le Client Secret n'est jamais nécessaire) :
        <div class="client-id-row">
          <input
            type="text"
            placeholder="Client ID Spotify"
            bind:value={clientIdInput}
            spellcheck="false"
            autocomplete="off"
          />
          <button onclick={handleSaveClientId} disabled={savingClientId || !clientIdInput.trim()}>
            {savingClientId ? "…" : "Enregistrer"}
          </button>
        </div>
      </li>
    </ol>

    <button
      class="primary"
      onclick={() => authStore.login()}
      disabled={authStore.status === "connecting" || !authStore.clientId}
    >
      {authStore.status === "connecting" ? "Connexion en cours…" : "Se connecter avec Spotify"}
    </button>

    {#if authStore.status === "connecting"}
      <p class="hint">Terminez la connexion dans votre navigateur, puis revenez ici.</p>
    {/if}
  {/if}

  {#if authStore.status === "error" && authStore.error}
    <p class="status status-error">{authStore.error}</p>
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

  .setup-steps {
    margin: 0;
    padding-left: 1.25rem;
    display: flex;
    flex-direction: column;
    gap: 0.75rem;
    font-size: 0.9rem;
  }

  .redirect-uri {
    display: flex;
    align-items: center;
    gap: 0.5rem;
    margin-top: 0.25rem;
  }

  .redirect-uri code {
    background: #1c1c22;
    color: #f2f2f5;
    padding: 0.25rem 0.5rem;
    border-radius: 6px;
    font-size: 0.85rem;
  }

  .client-id-row {
    display: flex;
    gap: 0.5rem;
    margin-top: 0.35rem;
  }

  input {
    flex: 1;
    padding: 0.4rem 0.6rem;
    border: 1px solid #3a3a42;
    border-radius: 6px;
    font-size: 0.9rem;
    background: #1c1c22;
    color: #f2f2f5;
  }

  button {
    cursor: pointer;
    border-radius: 6px;
    border: none;
    padding: 0.45rem 0.9rem;
    font-size: 0.9rem;
  }

  button:disabled {
    opacity: 0.5;
    cursor: not-allowed;
  }

  button.primary {
    background: #1db954;
    color: white;
    align-self: flex-start;
  }

  button.secondary {
    background: #2a2a32;
    color: #f2f2f5;
    align-self: flex-start;
  }

  button.link {
    background: none;
    border: none;
    color: #c084fc;
    text-decoration: underline;
    padding: 0;
    font: inherit;
  }

  .status {
    font-size: 0.9rem;
    margin: 0;
  }

  .status-ok {
    color: #1db954;
  }

  .status-error {
    color: #e22134;
  }

  .hint {
    font-size: 0.85rem;
    opacity: 0.7;
    margin: 0;
  }
</style>

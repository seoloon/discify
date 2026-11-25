<script lang="ts">
  import { playerStore } from "../../stores/playerStore.svelte";
  import * as playerService from "../player/playerService";
  import type { Device } from "../../types/player";
  import Icon from "../player/Icon.svelte";

  let open = $state(false);
  let loading = $state(false);
  let devices = $state<Device[]>([]);
  let error = $state<string | null>(null);

  let activeDeviceName = $derived(playerStore.raw?.device.name ?? "Aucun appareil");

  async function toggleOpen() {
    open = !open;
    if (open) {
      loading = true;
      error = null;
      try {
        devices = await playerService.getDevices();
      } catch (e) {
        error = e instanceof Error ? e.message : String(e);
      } finally {
        loading = false;
      }
    }
  }

  async function selectDevice(device: Device) {
    if (!device.id) return;
    open = false;
    try {
      await playerService.transferDevice(device.id, true);
    } catch (e) {
      error = e instanceof Error ? e.message : String(e);
    }
  }
</script>

<div class="device-selector">
  <button class="device-btn" onclick={toggleOpen} title={activeDeviceName} aria-label="Choisir un appareil Spotify">
    <Icon name="device" size={14} />
  </button>
  {#if open}
    <div class="device-menu">
      {#if loading}
        <p class="status">Recherche des appareils…</p>
      {:else if error}
        <p class="status error">{error}</p>
      {:else if devices.length === 0}
        <p class="status">Aucun appareil trouvé.</p>
      {:else}
        {#each devices as device (device.id ?? device.name)}
          <button class="device-item" class:active={device.is_active} onclick={() => selectDevice(device)}>
            {device.name}
            <span class="type">{device.device_type}</span>
          </button>
        {/each}
      {/if}
    </div>
  {/if}
</div>

<style>
  .device-selector {
    position: relative;
  }

  .device-btn {
    background: none;
    border: none;
    color: inherit;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    padding: 4px;
    border-radius: 6px;
    opacity: 0.75;
  }

  .device-btn:hover {
    opacity: 1;
    background: rgba(255, 255, 255, 0.08);
  }

  .device-menu {
    position: absolute;
    bottom: 100%;
    right: 0;
    margin-bottom: 6px;
    background: #1a1a1e;
    border-radius: 8px;
    padding: 6px;
    min-width: 160px;
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.4);
    display: flex;
    flex-direction: column;
    gap: 2px;
    z-index: 10;
  }

  .device-item {
    display: flex;
    justify-content: space-between;
    align-items: center;
    gap: 8px;
    background: none;
    border: none;
    color: #fff;
    text-align: left;
    font-size: 0.75rem;
    padding: 5px 8px;
    border-radius: 5px;
    cursor: pointer;
  }

  .device-item:hover {
    background: rgba(255, 255, 255, 0.1);
  }

  .device-item.active {
    color: var(--discify-accent, #1db954);
  }

  .type {
    opacity: 0.5;
    font-size: 0.65rem;
  }

  .status {
    margin: 0;
    padding: 4px 8px;
    font-size: 0.75rem;
    opacity: 0.7;
  }

  .status.error {
    color: #ff8a8a;
  }
</style>

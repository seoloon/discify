<script lang="ts">
  import AuthPanel from "../auth/AuthPanel.svelte";
  import CustomizationPanel from "../appearance/CustomizationPanel.svelte";
  import WindowBehaviorPanel from "../widget/WindowBehaviorPanel.svelte";

  type Section = "account" | "appearance" | "behavior";

  const SECTIONS: { id: Section; label: string; icon: string }[] = [
    { id: "account", label: "Compte", icon: "🎧" },
    { id: "appearance", label: "Apparence", icon: "🎨" },
    { id: "behavior", label: "Comportement", icon: "🪟" },
  ];

  let active = $state<Section>("appearance");
</script>

<div class="shell">
  <nav class="sidebar">
    <span class="brand">Discify</span>
    {#each SECTIONS as section (section.id)}
      <button
        class="nav-item"
        class:active={active === section.id}
        onclick={() => (active = section.id)}
      >
        <span class="ico">{section.icon}</span>
        {section.label}
      </button>
    {/each}
  </nav>

  <div class="content">
    {#if active === "account"}
      <AuthPanel />
    {:else if active === "appearance"}
      <CustomizationPanel />
    {:else if active === "behavior"}
      <WindowBehaviorPanel />
    {/if}
  </div>
</div>

<style>
  .shell {
    display: flex;
    height: 100vh;
    box-sizing: border-box;
  }

  .sidebar {
    width: 190px;
    flex-shrink: 0;
    background: #131318;
    border-right: 1px solid #212128;
    padding: 18px 12px;
    display: flex;
    flex-direction: column;
    gap: 4px;
    box-sizing: border-box;
  }

  .brand {
    font-size: 0.95rem;
    font-weight: 800;
    letter-spacing: -0.02em;
    padding: 0 8px 14px;
    color: #f2f2f5;
  }

  .nav-item {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 9px 10px;
    border-radius: 8px;
    font-size: 0.85rem;
    color: #b4b4bd;
    background: none;
    border: none;
    font: inherit;
    cursor: pointer;
    text-align: left;
  }

  .nav-item:hover {
    background: #1a1a20;
    color: #f2f2f5;
  }

  .nav-item.active {
    background: linear-gradient(135deg, rgba(168, 85, 247, 0.18), rgba(168, 85, 247, 0.06));
    color: #fff;
    box-shadow: inset 2px 0 0 #a855f7;
  }

  .ico {
    width: 18px;
    display: flex;
    align-items: center;
    justify-content: center;
    opacity: 0.85;
  }

  .content {
    flex: 1;
    min-width: 0;
    overflow-y: auto;
    padding: 22px 26px;
    box-sizing: border-box;
    scrollbar-width: none; /* Firefox */
  }

  .content::-webkit-scrollbar {
    display: none; /* WebView2/Chromium */
  }
</style>

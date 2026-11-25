<script lang="ts">
  let { checked, onchange, title, desc }: {
    checked: boolean;
    onchange: (checked: boolean) => void;
    title: string;
    desc?: string;
  } = $props();
</script>

<label class="toggle-row">
  <span class="text">
    <span class="title">{title}</span>
    {#if desc}<span class="desc">{desc}</span>{/if}
  </span>
  <input
    type="checkbox"
    role="switch"
    aria-checked={checked}
    {checked}
    onchange={(e) => onchange((e.target as HTMLInputElement).checked)}
  />
</label>

<style>
  .toggle-row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 1rem;
    padding: 0.55rem 0;
    cursor: pointer;
  }

  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
    min-width: 0;
  }

  .title {
    font-size: 0.85rem;
    color: #f2f2f5;
  }

  .desc {
    font-size: 0.72rem;
    color: #9a9aa5;
  }

  input[type="checkbox"] {
    appearance: none;
    width: 36px;
    height: 21px;
    border-radius: 999px;
    background: #2c2c34;
    position: relative;
    cursor: pointer;
    flex-shrink: 0;
    margin: 0;
    transition: background 0.15s ease;
  }

  input[type="checkbox"]::before {
    content: "";
    position: absolute;
    top: 2px;
    left: 2px;
    width: 17px;
    height: 17px;
    border-radius: 50%;
    background: #cfcfd6;
    transition: transform 0.15s ease, background 0.15s ease;
  }

  input[type="checkbox"]:checked {
    background: #a855f7;
  }

  input[type="checkbox"]:checked::before {
    transform: translateX(15px);
    background: #fff;
  }
</style>

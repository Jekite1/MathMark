<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";

  let {
    value = "",
    onChange = () => {},
  }: {
    value?: string;
    onChange?: (name: string) => void;
  } = $props();

  let fonts = $state<string[]>([]);
  let open = $state(false);
  let query = $state("");
  let active = $state(0);
  let inputEl: HTMLInputElement | undefined = $state();
  let blurTimer: ReturnType<typeof setTimeout> | undefined;

  onMount(async () => {
    try {
      fonts = await invoke<string[]>("list_fonts");
    } catch {
      fonts = [];
    }
  });

  $effect(() => {
    query = value;
  });

  const filtered = $derived.by(() => {
    const q = query.trim().toLowerCase();
    const list = q ? fonts.filter((f) => f.toLowerCase().includes(q)) : fonts;
    return list.slice(0, 80);
  });

  function pick(name: string) {
    query = name;
    onChange(name);
    open = false;
  }

  function commitActive() {
    const name = filtered[Math.min(active, filtered.length - 1)];
    if (name) pick(name);
    else if (query.trim()) pick(query.trim());
  }

  function onBlur() {
    blurTimer = setTimeout(() => {
      open = false;
      const typed = query.trim();
      if (typed && typed !== value) onChange(typed);
    }, 130);
  }
</script>

<div class="fp">
  <input
    bind:this={inputEl}
    bind:value={query}
    placeholder="System font…"
    spellcheck="false"
    onfocus={() => {
      clearTimeout(blurTimer);
      open = true;
    }}
    onblur={onBlur}
    oninput={() => {
      open = true;
      active = 0;
    }}
    onkeydown={(e) => {
      if (e.key === "ArrowDown") {
        e.preventDefault();
        open = true;
        if (filtered.length) active = (active + 1) % filtered.length;
      } else if (e.key === "ArrowUp") {
        e.preventDefault();
        open = true;
        if (filtered.length) active = (active - 1 + filtered.length) % filtered.length;
      } else if (e.key === "Enter") {
        e.preventDefault();
        commitActive();
      } else if (e.key === "Escape") {
        e.preventDefault();
        query = value;
        open = false;
        inputEl?.blur();
      }
    }}
  />
  {#if open}
    <div class="fp-list">
      {#if filtered.length === 0}
        <div class="fp-empty">No fonts found</div>
      {:else}
        {#each filtered as f, i}
          <button
            type="button"
            class:active={i === active}
            onmousedown={(e) => e.preventDefault()}
            onclick={() => pick(f)}
          >
            <span class="fp-name" style={`font-family:"${f}", sans-serif`}>{f}</span>
          </button>
        {/each}
      {/if}
    </div>
  {/if}
</div>

<style>
  .fp {
    position: relative;
  }
  .fp input {
    width: 148px;
    font-size: 12px;
    padding: 4px 8px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--input-bg, #fff);
    color: var(--text, #1a1a1a);
    outline: none;
  }
  .fp input:focus {
    border-color: var(--accent, #2563eb);
  }
  .fp-list {
    position: absolute;
    top: calc(100% + 4px);
    left: 0;
    z-index: 150;
    width: 240px;
    max-height: 280px;
    overflow: auto;
    background: var(--menu-bg, #fff);
    border: 1px solid var(--border);
    border-radius: 8px;
    box-shadow: 0 10px 30px rgba(15, 23, 42, 0.2);
    padding: 4px;
  }
  .fp-list button {
    display: block;
    width: 100%;
    text-align: left;
    border: none;
    background: none;
    color: var(--text, #1a1a1a);
    padding: 5px 8px;
    border-radius: 5px;
    cursor: pointer;
    font-size: 13px;
  }
  .fp-list button:hover,
  .fp-list button.active {
    background: var(--hover-soft, #f0f4ff);
  }
  .fp-name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
    display: block;
  }
  .fp-empty {
    padding: 10px;
    font-size: 12px;
    color: var(--muted, #888);
    text-align: center;
  }
</style>

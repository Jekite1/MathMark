<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import FileTree from "./FileTree.svelte";

  interface Entry {
    name: string;
    path: string;
    is_dir: boolean;
    loaded?: boolean;
    children?: Entry[];
  }

  let {
    root = "",
    onOpen = () => {},
  }: {
    root?: string;
    onOpen?: (path: string) => void;
  } = $props();

  let entries = $state<Entry[]>([]);
  let loadedRoot = $state("");
  let expanded = $state<Set<string>>(new Set());

  async function load(path: string): Promise<Entry[]> {
    try {
      return await invoke<Entry[]>("list_dir", { path });
    } catch {
      return [];
    }
  }

  async function loadRoot() {
    if (!root) return;
    loadedRoot = root;
    entries = await load(root);
  }

  onMount(loadRoot);

  $effect(() => {
    if (root && root !== loadedRoot) loadRoot();
  });

  async function toggle(e: Entry) {
    if (e.is_dir) {
      if (e.loaded) {
        expanded.delete(e.path);
        expanded = new Set(expanded);
      } else {
        e.children = await load(e.path);
        e.loaded = true;
        expanded = new Set(expanded).add(e.path);
      }
    } else {
      onOpen(e.path);
    }
  }

  function open(e: Entry) {
    toggle(e);
  }
</script>

<div class="file-tree">
  {#if !root}
    <div class="ft-hint">Open a file to browse its folder</div>
  {:else}
    <div class="ft-root">{root}</div>
    <ul>
      {#each entries as entry}
        <li>
          <button type="button" class="ft-row" onclick={() => open(entry)}>
            <span class="ft-chevron">{entry.is_dir ? (expanded.has(entry.path) ? "▾" : "▸") : ""}</span>
            <span class="ft-icon">{entry.is_dir ? "📁" : "📄"}</span>
            <span class="ft-name">{entry.name}</span>
          </button>
          {#if entry.is_dir && expanded.has(entry.path)}
            <FileTree root={entry.path} {onOpen} />
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</div>

<style>
  .file-tree {
    height: 100%;
    overflow: auto;
    font-size: 12.5px;
    padding: 6px 4px;
  }
  .ft-root {
    font-size: 10px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: var(--muted);
    padding: 4px 8px;
    word-break: break-all;
  }
  ul {
    list-style: none;
    margin: 0;
    padding: 0;
  }
  li {
    margin: 0;
  }
  .ft-row {
    display: flex;
    align-items: center;
    gap: 4px;
    width: 100%;
    padding: 3px 8px;
    border: none;
    border-radius: 5px;
    background: none;
    text-align: left;
    cursor: pointer;
    color: var(--text, #1a1a1a);
  }
  .ft-row:hover {
    background: var(--hover-soft, #f0f4ff);
  }
  .ft-chevron {
    width: 12px;
    font-size: 10px;
    color: var(--muted);
  }
  .ft-icon {
    font-size: 12px;
  }
  .ft-name {
    white-space: nowrap;
    overflow: hidden;
    text-overflow: ellipsis;
  }
  .ft-hint {
    padding: 12px 8px;
    color: var(--muted);
    font-size: 12px;
  }
</style>

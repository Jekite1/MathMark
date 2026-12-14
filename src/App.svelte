<script lang="ts">
  import { onMount } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import Editor from "./Editor.svelte";
  import Preview from "./Preview.svelte";
  import type { Projection } from "./types";

  // macOS uses the native global menu (File > Open/Save) instead of buttons.
  const isMac = navigator.userAgent.includes("Macintosh");

  type Mode = "source" | "split" | "sheet";
  const MODES: { id: Mode; label: string }[] = [
    { id: "source", label: "Source" },
    { id: "split", label: "Split" },
    { id: "sheet", label: "Sheet" },
  ];

  let mode = $state<Mode>("split");

  let source = $state(`# Weir discharge

\`b = 12.5 m\`
\`H = 2.4 m\`
\`mu = 0.385\`
\`g = 9.81 m/s^2\`

## Calculation
\`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s\`

## Table Q = f(H)

| H [m] | Q [m^3/s] |
| :--- | :--- |
| 0.5 | \`= mu * b * sqrt(2 * g) * A2^(3/2)\` |
| 1.0 | \`= mu * b * sqrt(2 * g) * A3^(3/2)\` |
| 2.4 | \`= mu * b * sqrt(2 * g) * A4^(3/2)\` |

## Plot

@plot(Q(H), H = 0..3 m)`);

  let currentPath = $state<string | null>(null);

  let projection = $state<Projection>({
    blocks: [],
    diagnostics: [],
    pills: [],
  });

  let timer: ReturnType<typeof setTimeout> | undefined;

  async function compute() {
    projection = await invoke<Projection>("compute", { source });
  }

  function onInput(v: string) {
    source = v;
    clearTimeout(timer);
    timer = setTimeout(compute, 200);
  }

  async function openFile() {
    const path = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "MathMark", extensions: ["calc.md", "md"] }],
    });
    if (typeof path === "string") {
      try {
        source = await invoke<string>("load_file", { path });
        currentPath = path;
        await compute();
      } catch (e) {
        console.error(e);
      }
    }
  }

  async function saveFile() {
    let path = currentPath;
    if (!path) {
      const picked = await save({
        filters: [{ name: "MathMark", extensions: ["calc.md"] }],
      });
      if (typeof picked !== "string") return;
      path = picked;
    }
    try {
      await invoke("store_file", { path, content: source });
      currentPath = path;
    } catch (e) {
      console.error(e);
    }
  }

  let editing = $state<{
    start: number;
    end: number;
    name: string;
    text: string;
    x: number;
    y: number;
  } | null>(null);

  function openEditor(
    start: number,
    end: number,
    name: string,
    x: number,
    y: number,
  ) {
    editing = { start, end, name, text: source.slice(start, end), x, y };
  }

  function onEditDefinition(
    start: number,
    end: number,
    name: string,
    x: number,
    y: number,
  ) {
    openEditor(start, end, name, x, y);
  }

  function onEditCell(
    start: number,
    end: number,
    label: string,
    x: number,
    y: number,
  ) {
    openEditor(start, end, label, x, y);
  }

  function focusOnMount(node: HTMLTextAreaElement) {
    queueMicrotask(() => node.focus());
  }

  function applyEdit() {
    if (editing) {
      source =
        source.slice(0, editing.start) + editing.text + source.slice(editing.end);
      editing = null;
      compute();
    }
  }

  compute();

  onMount(() => {
    const unlisteners: (() => void)[] = [];
    listen("menu-open", () => openFile()).then((fn) => unlisteners.push(fn));
    listen("menu-save", () => saveFile()).then((fn) => unlisteners.push(fn));
    return () => unlisteners.forEach((fn) => fn());
  });
</script>

<div class="app">
  <header class="bar">
    <span class="brand">MathMark</span>
    {#if !isMac}
      <button onclick={openFile}>Open</button>
      <button onclick={saveFile}>Save</button>
    {/if}
    <div class="modes">
      {#each MODES as m}
        <button
          class:active={mode === m.id}
          onclick={() => (mode = m.id)}
        >
          {m.label}
        </button>
      {/each}
    </div>
    <span class="path">{currentPath ?? "untitled.calc.md"}</span>
  </header>
  <div class="panes">
    {#if mode !== "sheet"}
      <div class="pane">
        <Editor
          value={source}
          pills={projection.pills}
          diagnostics={projection.diagnostics}
          variables={projection.blocks
            .filter((b) => b.type === "definition")
            .map((b) => b.name)}
          {onInput}
        />
      </div>
    {/if}
    {#if mode !== "source"}
      <div class="pane right">
        <Preview {projection} {onEditDefinition} {onEditCell} />
      </div>
    {/if}
  </div>

  {#if editing}
    <div class="popover" style={`left:${editing.x}px;top:${editing.y}px`}>
      <div class="pop-title">Edit <code>{editing.name}</code></div>
      <textarea
        bind:value={editing.text}
        rows={3}
        use:focusOnMount
        onkeydown={(e) => {
          if (e.key === "Enter" && (e.metaKey || e.ctrlKey)) {
            e.preventDefault();
            applyEdit();
          } else if (e.key === "Escape") {
            e.preventDefault();
            editing = null;
          }
        }}
      ></textarea>
      <div class="pop-actions">
        <button onclick={applyEdit}>Apply</button>
        <button onclick={() => (editing = null)}>Cancel</button>
      </div>
    </div>
  {/if}
</div>

<style>
  :global(html, body, #app) {
    height: 100%;
    margin: 0;
  }
  .app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    font-family: system-ui, sans-serif;
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 0.75rem;
    padding: 0.5rem 1rem;
    border-bottom: 1px solid #ddd;
    background: #fafafa;
  }
  .brand {
    font-weight: 600;
    margin-right: 0.5rem;
  }
  .modes {
    display: flex;
    border: 1px solid #ccc;
    border-radius: 5px;
    overflow: hidden;
  }
  .modes button {
    border: none;
    border-radius: 0;
    background: #fff;
    padding: 4px 14px;
  }
  .modes button + button {
    border-left: 1px solid #ccc;
  }
  .modes button.active {
    background: #2563eb;
    color: #fff;
  }
  .path {
    margin-left: auto;
    color: #888;
    font-size: 13px;
    font-family: ui-monospace, monospace;
  }
  button {
    padding: 3px 12px;
    border: 1px solid #ccc;
    border-radius: 4px;
    background: #fff;
    cursor: pointer;
  }
  button:hover {
    background: #f0f0f0;
  }
  .modes button:hover {
    background: #eee;
  }
  .modes button.active:hover {
    background: #2563eb;
  }
  .panes {
    flex: 1;
    display: flex;
    min-height: 0;
  }
  .pane {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    border-right: 1px solid #ddd;
  }
  .pane.right {
    overflow: auto;
  }
  .popover {
    position: fixed;
    z-index: 200;
    background: #fff;
    border: 1px solid #ccc;
    border-radius: 8px;
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.18);
    padding: 10px;
    min-width: 260px;
  }
  .pop-title {
    font-size: 13px;
    margin-bottom: 6px;
    color: #555;
  }
  .popover textarea {
    width: 100%;
    box-sizing: border-box;
    font-family: ui-monospace, monospace;
    font-size: 13px;
    border: 1px solid #ccc;
    border-radius: 4px;
    padding: 6px;
    resize: vertical;
  }
  .pop-actions {
    display: flex;
    gap: 6px;
    justify-content: flex-end;
    margin-top: 8px;
  }
</style>

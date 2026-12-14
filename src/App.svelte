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

  let mode: Mode = "split";

  let source = `# Weir discharge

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

@plot(Q(H), H = 0..3 m)`;

  let currentPath: string | null = null;

  let projection: Projection = {
    blocks: [],
    diagnostics: [],
    pills: [],
  };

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
        <Preview {projection} />
      </div>
    {/if}
  </div>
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
</style>

<script lang="ts">
  import { onMount, tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import Editor from "./Editor.svelte";
  import Preview from "./Preview.svelte";
  import SettingsPanel from "./SettingsPanel.svelte";
  import { SNIPPET_GROUPS } from "./snippets";
  import {
    DEFAULT_SETTINGS,
    loadSettings,
    saveSettings,
    type AppSettings,
  } from "./settings";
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
  let savedSource = $state<string | null>(null);
  let dirty = $derived(savedSource !== null && source !== savedSource);
  let editor: Editor | undefined = $state();
  let showSnippets = $state(false);
  let showSettings = $state(false);
  let settings = $state<AppSettings>(loadSettings());

  $effect(() => {
    saveSettings(settings);
  });

  function resetSettings() {
    settings = { ...DEFAULT_SETTINGS };
  }

  async function insertSnippet(code: string) {
    showSnippets = false;
    if (mode === "sheet") {
      mode = "split";
      await tick();
    }
    editor?.insertText(code);
  }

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
        savedSource = source;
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
      savedSource = source;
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
    savedSource = source;
    const unlisteners: (() => void)[] = [];
    listen("menu-open", () => openFile()).then((fn) => unlisteners.push(fn));
    listen("menu-save", () => saveFile()).then((fn) => unlisteners.push(fn));
    listen("menu-settings", () => (showSettings = true)).then((fn) =>
      unlisteners.push(fn),
    );
    return () => unlisteners.forEach((fn) => fn());
  });
</script>

<svelte:window
  onclick={() => (showSnippets = false)}
  onkeydown={(e) => {
    if (e.key === "Escape") {
      showSnippets = false;
      editing = null;
      showSettings = false;
    }
  }}
/>

<div
  class="app"
  style={`--output-font:${settings.outputFont};--output-size:${settings.outputFontSize}px;--editor-size:${settings.editorFontSize}px`}
>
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
    <div class="snippets-wrap" onclick={(e) => e.stopPropagation()} role="presentation">
      <button class="snippets-btn" onclick={() => (showSnippets = !showSnippets)}>
        Formulas ▾
      </button>
      {#if showSnippets}
        <div class="snippets-panel">
          {#each SNIPPET_GROUPS as group}
            <div class="snippet-group">
              <div class="snippet-title">{group.title}</div>
              {#each group.items as item}
                <button
                  type="button"
                  class="snippet"
                  title={item.hint}
                  onclick={() => insertSnippet(item.code)}
                >
                  <span class="snippet-label">{item.label}</span>
                  <span class="snippet-hint">{item.hint}</span>
                </button>
              {/each}
            </div>
          {/each}
        </div>
      {/if}
    </div>
    <button
      type="button"
      class="settings-btn"
      title="Settings"
      onclick={() => (showSettings = true)}
    >
      ⚙ Settings
    </button>
    <span class="path" class:dirty
      >{currentPath ?? "untitled.calc.md"}{dirty ? " ●" : ""}</span
    >
  </header>
  <div class="panes">
    {#if mode !== "sheet"}
      <div class="pane">
        <Editor
          bind:this={editor}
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
        <Preview
          {projection}
          showSubstituted={settings.showSubstituted}
          {onEditDefinition}
          {onEditCell}
        />
      </div>
    {/if}
  </div>

  {#if editing}
    <div
      class="popover-backdrop"
      role="presentation"
      onclick={() => (editing = null)}
    ></div>
    <div
      class="popover"
      role="dialog"
      aria-label="Edit formula"
      tabindex="-1"
      style={`left:${editing.x}px;top:${editing.y}px`}
      onclick={(e) => e.stopPropagation()}
      onkeydown={() => {}}
    >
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
        <span class="pop-hint">⌘↵ apply · Esc close</span>
        <button onclick={() => (editing = null)}>Cancel</button>
        <button class="primary" onclick={applyEdit}>Apply</button>
      </div>
    </div>
  {/if}

  {#if showSettings}
    <SettingsPanel
      bind:settings
      onReset={resetSettings}
      onClose={() => (showSettings = false)}
    />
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
  .snippets-wrap {
    position: relative;
  }
  .snippets-panel {
    position: absolute;
    top: calc(100% + 6px);
    left: 0;
    z-index: 150;
    background: #fff;
    border: 1px solid #ccc;
    border-radius: 8px;
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.16);
    padding: 8px;
    width: 320px;
    max-height: 70vh;
    overflow: auto;
  }
  .snippet-group + .snippet-group {
    margin-top: 8px;
    border-top: 1px solid #eee;
    padding-top: 8px;
  }
  .snippet-title {
    font-size: 11px;
    text-transform: uppercase;
    letter-spacing: 0.04em;
    color: #888;
    padding: 2px 6px 4px;
  }
  .snippet {
    display: flex;
    flex-direction: column;
    align-items: flex-start;
    width: 100%;
    border: none;
    background: none;
    padding: 5px 6px;
    border-radius: 4px;
    text-align: left;
  }
  .snippet:hover {
    background: #f0f4ff;
  }
  .snippet-label {
    font-size: 13px;
  }
  .snippet-hint {
    font-size: 11px;
    color: #888;
    font-family: ui-monospace, monospace;
  }
  .path {
    margin-left: auto;
    color: #888;
    font-size: 13px;
    font-family: ui-monospace, monospace;
  }
  .path.dirty {
    color: #b45309;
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
  .settings-btn {
    margin-left: auto;
    background: #fff;
  }
  .settings-btn + .path {
    margin-left: 0;
  }
  .popover-backdrop {
    position: fixed;
    inset: 0;
    z-index: 199;
    background: transparent;
  }
  .popover {
    position: fixed;
    z-index: 200;
    background: #fff;
    border: 1px solid #ccc;
    border-radius: 8px;
    box-shadow: 0 8px 30px rgba(0, 0, 0, 0.18);
    padding: 10px;
    min-width: 280px;
    max-width: min(560px, calc(100vw - 24px));
  }
  .pop-hint {
    margin-right: auto;
    color: #999;
    font-size: 11px;
    font-family: ui-monospace, monospace;
  }
  .pop-actions button.primary {
    background: #2563eb;
    border-color: #2563eb;
    color: #fff;
  }
  .pop-actions button.primary:hover {
    background: #1d4ed8;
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

<script lang="ts">
  import { onMount, tick } from "svelte";
  import { invoke } from "@tauri-apps/api/core";
  import { listen } from "@tauri-apps/api/event";
  import { open, save } from "@tauri-apps/plugin-dialog";
  import { themeById } from "./themes";
  import Editor from "./Editor.svelte";
  import Preview from "./Preview.svelte";
  import SettingsPanel from "./SettingsPanel.svelte";
  import TableBuilder from "./TableBuilder.svelte";
  import FormulasPanel from "./FormulasPanel.svelte";
  import FontPicker from "./FontPicker.svelte";
  import FileTree from "./FileTree.svelte";
  import {
    DEFAULT_SETTINGS,
    fontCss,
    loadSettings,
    saveSettings,
    type AppSettings,
  } from "./settings";
  import type { Projection } from "./types";

  // macOS uses the native global menu (File > Open/Save, View, Settings).
  const isMac = navigator.userAgent.includes("Macintosh");

  type Mode = "source" | "split" | "sheet";
  const MODES: { id: Mode; label: string; icon: string }[] = [
    {
      id: "source",
      label: "Source",
      icon: '<svg viewBox="0 0 24 24" width="15" height="15"><path fill="currentColor" d="M9.4 4.6 8 6l6 6-6 6 1.4 1.4L16.8 12z"/><path fill="currentColor" d="M14.6 4.6 16 6l-6 6 6 6-1.4 1.4L7.2 12z"/></svg>',
    },
    {
      id: "split",
      label: "Split",
      icon: '<svg viewBox="0 0 24 24" width="15" height="15"><rect x="3" y="4" width="8" height="16" rx="1" fill="none" stroke="currentColor" stroke-width="1.6"/><rect x="13" y="4" width="8" height="16" rx="1" fill="none" stroke="currentColor" stroke-width="1.6"/></svg>',
    },
    {
      id: "sheet",
      label: "Sheet",
      icon: '<svg viewBox="0 0 24 24" width="15" height="15"><rect x="3" y="3" width="18" height="18" rx="1.5" fill="none" stroke="currentColor" stroke-width="1.6"/><path stroke="currentColor" stroke-width="1.6" d="M3 9h18M3 15h18M9 3v18M15 3v18"/></svg>',
    },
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
  let cursorOffset = $state(0);
  let showSnippets = $state(false);
  let showSettings = $state(false);
  let showTableBuilder = $state(false);
  let showSidebar = $state(false);
  const sidebarRoot = $derived(
    currentPath ? currentPath.slice(0, Math.max(0, currentPath.lastIndexOf("/"))) : "",
  );
  let dragging = $state(false);
  let settings = $state<AppSettings>(loadSettings());

  $effect(() => {
    saveSettings(settings);
  });

  function resetSettings() {
    settings = { ...DEFAULT_SETTINGS };
  }

  function adjustFont(delta: number) {
    settings.outputFontSize = Math.min(
      28,
      Math.max(11, settings.outputFontSize + delta),
    );
  }

  function cycleTheme() {
    settings.theme = activeTheme.native === "dark" ? "light" : "dark";
  }

  const activeTheme = $derived(themeById(settings.theme));
  const themeVars = $derived(
    Object.entries(activeTheme.vars)
      .map(([k, v]) => `${k}:${v}`)
      .join(";"),
  );

  $effect(() => {
    invoke("set_window_theme", { dark: activeTheme.native === "dark" }).catch(() => {});
  });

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
    timer = setTimeout(compute, 120);
  }

  const IMPORT_EXTENSIONS = ["txt", "pdf", "docx", "xlsx", "csv"];

  function fileExt(path: string): string {
    const name = path.slice(path.lastIndexOf("/") + 1).toLowerCase();
    const idx = name.lastIndexOf(".");
    return idx >= 0 ? name.slice(idx + 1) : "";
  }

  async function openAny(path: string) {
    const ext = fileExt(path);
    try {
      if (IMPORT_EXTENSIONS.includes(ext)) {
        source = await invoke<string>("import_file", { path });
        savedSource = null;
        currentPath = null;
        if (mode === "source") mode = "split";
        await compute();
      } else {
        source = await invoke<string>("load_file", { path });
        savedSource = source;
        currentPath = path;
        await compute();
      }
    } catch (e) {
      console.error("open failed:", e);
    }
  }

  async function openFile() {
    const path = await open({
      multiple: false,
      directory: false,
      filters: [
        { name: "MathMark", extensions: ["calc.md", "md"] },
        { name: "Importable", extensions: IMPORT_EXTENSIONS },
      ],
    });
    if (typeof path === "string") await openAny(path);
  }

  async function importIntoDocument() {
    const path = await open({
      multiple: false,
      directory: false,
      filters: [{ name: "Importable", extensions: IMPORT_EXTENSIONS }],
    });
    if (typeof path !== "string") return;
    try {
      const markdown = await invoke<string>("import_file", { path });
      if (mode === "sheet") {
        mode = "split";
        await tick();
      }
      const sep = source.length > 0 && !source.endsWith("\n") ? "\n\n" : "\n";
      editor?.insertText(sep + markdown.trim() + "\n");
    } catch (e) {
      console.error("import failed:", e);
    }
  }

  async function openPath(path: string) {
    await openAny(path);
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

  async function insertSnippet(code: string) {
    showSnippets = false;
    if (mode === "sheet") {
      mode = "split";
      await tick();
    }
    editor?.insertText(code);
  }

  async function insertTableMarkdown(markdown: string) {
    showTableBuilder = false;
    if (mode === "sheet") {
      mode = "split";
      await tick();
    }
    editor?.insertText(markdown);
  }

  // ---- Formula / text popup editing -------------------------------------
  type EditKind = "definition" | "formula" | "literal" | "text";
  let editing = $state<{
    kind: EditKind;
    start: number;
    end: number;
    name: string;
    text: string;
    x: number;
    y: number;
  } | null>(null);

  function openEditor(
    kind: EditKind,
    start: number,
    end: number,
    name: string,
    x: number,
    y: number,
  ) {
    const left = Math.max(8, Math.min(x, window.innerWidth - 380));
    const top = Math.max(8, Math.min(y + 10, window.innerHeight - 230));
    editing = { kind, start, end, name, text: source.slice(start, end), x: left, y: top };
  }

  function onEditDefinition(start: number, end: number, name: string, x: number, y: number) {
    openEditor("definition", start, end, name, x, y);
  }

  function onEditCell(
    start: number,
    end: number,
    label: string,
    formula: boolean,
    x: number,
    y: number,
  ) {
    openEditor(formula ? "formula" : "literal", start, end, label, x, y);
  }

  function onReplaceText(start: number, end: number, text: string) {
    source = source.slice(0, start) + text + source.slice(end);
    compute();
  }

  // ---- Word-like text formatting toolbar ---------------------------------
  async function wrapFormat(prefix: string, suffix: string, placeholder: string) {
    if (mode === "sheet") {
      mode = "split";
      await tick();
    }
    editor?.formatWrap(prefix, suffix, placeholder);
  }

  const FONT_SIZES = [12, 13, 14, 16, 18, 20, 24, 28, 32, 40, 48];

  function applyFontSize(px: number) {
    wrapFormat(`<span style="font-size:${px}px">`, "</span>", "text");
  }

  const ALIGN_BUTTONS: { id: string; title: string; icon: string }[] = [
    {
      id: "left",
      title: "Align left",
      icon: '<svg viewBox="0 0 16 16" width="13" height="13"><path stroke="currentColor" stroke-width="1.5" d="M2 3h12M2 6.5h8M2 10h12M2 13.5h8"/></svg>',
    },
    {
      id: "center",
      title: "Align center",
      icon: '<svg viewBox="0 0 16 16" width="13" height="13"><path stroke="currentColor" stroke-width="1.5" d="M2 3h12M4 6.5h8M2 10h12M4 13.5h8"/></svg>',
    },
    {
      id: "right",
      title: "Align right",
      icon: '<svg viewBox="0 0 16 16" width="13" height="13"><path stroke="currentColor" stroke-width="1.5" d="M2 3h12M6 6.5h8M2 10h12M6 13.5h8"/></svg>',
    },
    {
      id: "justify",
      title: "Justify",
      icon: '<svg viewBox="0 0 16 16" width="13" height="13"><path stroke="currentColor" stroke-width="1.5" d="M2 3h12M2 6.5h12M2 10h12M2 13.5h12"/></svg>',
    },
  ];

  /** Replace the directive comment immediately above `lineStart`, or insert one. */
  function directiveEdit(lineStart: number, pattern: RegExp, directive: string) {
    const prevStart = lineStart <= 1 ? 0 : source.lastIndexOf("\n", lineStart - 2) + 1;
    const hasPrev = lineStart > 0;
    const prevLine = hasPrev ? source.slice(prevStart, lineStart - 1).trim() : "";
    if (hasPrev && pattern.test(prevLine)) {
      source = source.slice(0, prevStart) + directive + "\n" + source.slice(lineStart);
    } else {
      source = source.slice(0, lineStart) + directive + "\n" + source.slice(lineStart);
    }
  }

  function setAlign(align: string, blockStart?: number) {
    const blocks = projection.blocks;
    const pos = blockStart ?? cursorOffset;
    let target: { start: number; end: number } | null = null;
    for (const b of blocks) {
      if (b.type === "heading" || b.type === "paragraph") {
        if (blockStart !== undefined ? b.start === blockStart : b.start <= pos && pos <= b.end) {
          target = b;
          break;
        }
      }
    }
    if (!target) {
      // Fall back to the block closest to the caret on the same line.
      for (const b of blocks) {
        if ((b.type === "heading" || b.type === "paragraph") && b.end > 0) {
          const lineEnd = source.indexOf("\n", b.start);
          const end = lineEnd < 0 ? source.length : lineEnd;
          if (b.start <= pos && pos <= end) {
            target = b;
            break;
          }
        }
      }
    }
    if (!target) return;
    const lineStart =
      target.start <= 0 ? 0 : source.lastIndexOf("\n", target.start - 1) + 1;
    directiveEdit(lineStart, /^<!--\s*@?align[:\s]/, `<!-- @align ${align} -->`);
    compute();
  }

  function setTableStyle(start: number, layout: string, align: string) {
    const lineStart = start <= 0 ? 0 : source.lastIndexOf("\n", start - 1) + 1;
    directiveEdit(
      lineStart,
      /^<!--\s*@?table[:\s]/,
      `<!-- @table layout=${layout} align=${align} -->`,
    );
    compute();
  }

  async function toggleLinePrefix(prefix: string, heading = false) {
    if (mode === "sheet") {
      mode = "split";
      await tick();
    }
    const pos = cursorOffset;
    const lineStart = pos <= 0 ? 0 : source.lastIndexOf("\n", pos - 1) + 1;
    const lineEndNl = source.indexOf("\n", lineStart);
    const lineEnd = lineEndNl < 0 ? source.length : lineEndNl;
    const line = source.slice(lineStart, lineEnd);
    let next: string;
    if (heading) {
      const stripped = line.replace(/^#{1,6}\s+/, "");
      next = line.startsWith(prefix) ? stripped : prefix + stripped;
    } else {
      next = line.startsWith(prefix) ? line.slice(prefix.length) : prefix + line;
    }
    source = source.slice(0, lineStart) + next + source.slice(lineEnd);
    cursorOffset = Math.min(source.length, lineStart + next.length);
    compute();
    requestAnimationFrame(() => editor?.gotoOffset(cursorOffset));
  }

  function focusOnMount(node: HTMLTextAreaElement) {
    queueMicrotask(() => {
      node.focus();
      const len = node.value.length;
      node.setSelectionRange(len, len);
    });
  }

  function applyEdit() {
    if (!editing) return;
    let replacement = editing.text;
    if (editing.kind === "literal") {
      const t = editing.text.trim();
      replacement = t.startsWith("=") ? "`" + t.replace(/`/g, "") + "`" : editing.text;
    }
    source =
      source.slice(0, editing.start) + replacement + source.slice(editing.end);
    editing = null;
    compute();
  }

  // ---- Resizable split pane ---------------------------------------------
  function startResize(e: PointerEvent) {
    e.preventDefault();
    const panes = (e.currentTarget as HTMLElement).parentElement;
    if (!panes) return;
    dragging = true;
    const rect = panes.getBoundingClientRect();
    const move = (ev: PointerEvent) => {
      const ratio = (ev.clientX - rect.left) / rect.width;
      settings.splitRatio = Math.min(0.8, Math.max(0.2, ratio));
    };
    const up = () => {
      dragging = false;
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", up);
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", up);
  }

  function adjustSplit(delta: number) {
    settings.splitRatio = Math.min(0.8, Math.max(0.2, settings.splitRatio + delta));
  }

  // ---- Find bar ----------------------------------------------------------
  let showFind = $state(false);
  let findQuery = $state("");
  let findReplace = $state("");
  let findCase = $state(false);
  let findIndex = $state(0);
  let findInput: HTMLInputElement | undefined = $state();

  interface FindMatch {
    start: number;
    end: number;
  }

  interface FindEntry {
    start: number;
    end: number;
    text: string;
    exact: boolean;
  }

  // Search source lines (exact substring jumps) plus computed definition
  // values (jump to the whole definition).
  const searchEntries = $derived.by<FindEntry[]>(() => {
    const out: FindEntry[] = [];
    let off = 0;
    for (const line of source.split("\n")) {
      out.push({ start: off, end: off + line.length, text: line, exact: true });
      off += line.length + 1;
    }
    for (const b of projection.blocks) {
      if (b.type === "definition" && b.start < b.end) {
        out.push({ start: b.start, end: b.end, text: b.value, exact: false });
      }
    }
    return out;
  });

  const findMatches = $derived.by<FindMatch[]>(() => {
    const q = findQuery;
    if (!q) return [];
    const needle = findCase ? q : q.toLowerCase();
    const seen = new Map<number, FindMatch>();
    for (const e of searchEntries) {
      const text = findCase ? e.text : e.text.toLowerCase();
      let idx = 0;
      while (seen.size < 500) {
        const i = text.indexOf(needle, idx);
        if (i < 0) break;
        const match: FindMatch = e.exact
          ? { start: e.start + i, end: e.start + i + needle.length }
          : { start: e.start, end: e.end };
        if (!seen.has(match.start)) seen.set(match.start, match);
        idx = i + Math.max(1, needle.length);
      }
    }
    return [...seen.values()].sort((a, b) => a.start - b.start);
  });

  async function openFind() {
    showFind = true;
    if (mode === "sheet") mode = "split";
    await tick();
    findInput?.focus();
    findInput?.select();
  }

  async function jumpToMatch(delta: number) {
    await tick();
    const ms = findMatches;
    if (!ms.length) return;
    findIndex = ((findIndex + delta) % ms.length + ms.length) % ms.length;
    const m = ms[findIndex];
    editor?.gotoOffset(m.start, m.end);
  }

  function onFindInput() {
    findIndex = 0;
    jumpToMatch(0);
  }

  function closeFind() {
    showFind = false;
    editor?.focus();
  }

  async function replaceCurrent() {
    const ms = findMatches;
    if (!ms.length) return;
    const m = ms[Math.min(findIndex, ms.length - 1)];
    editor?.replaceRange(m.start, m.end, findReplace);
    await tick();
    if (findIndex >= findMatches.length) findIndex = Math.max(0, findMatches.length - 1);
    jumpToMatch(0);
  }

  function replaceAll() {
    const ms = [...findMatches].sort((a, b) => b.start - a.start);
    let text = source;
    for (const m of ms) {
      text = text.slice(0, m.start) + findReplace + text.slice(m.end);
    }
    source = text;
    compute();
  }

  compute();

  onMount(() => {
    savedSource = source;
    const unlisteners: (() => void)[] = [];
    const listenTo = (name: string, cb: () => void) => {
      listen(name, cb).then((fn) => unlisteners.push(fn));
    };
    listenTo("menu-open", openFile);
    listenTo("menu-import", importIntoDocument);
    listenTo("menu-save", saveFile);
    listenTo("menu-settings", () => (showSettings = true));
    listenTo("menu-find", openFind);
    listenTo("menu-mode-source", () => (mode = "source"));
    listenTo("menu-mode-split", () => (mode = "split"));
    listenTo("menu-mode-sheet", () => (mode = "sheet"));
    listenTo("menu-font-increase", () => adjustFont(1));
    listenTo("menu-font-decrease", () => adjustFont(-1));
    listenTo("menu-font-reset", () => (settings.outputFontSize = DEFAULT_SETTINGS.outputFontSize));
    listenTo("menu-theme-toggle", cycleTheme);
    const onKey = (e: KeyboardEvent) => {
      if ((e.metaKey || e.ctrlKey) && e.key.toLowerCase() === "f") {
        e.preventDefault();
        openFind();
      }
    };
    window.addEventListener("keydown", onKey, true);
    return () => {
      window.removeEventListener("keydown", onKey, true);
      unlisteners.forEach((fn) => fn());
    };
  });

  function onWindowClick(e: MouseEvent) {
    showSnippets = false;
    const target = e.target as Element | null;
    if (
      editing &&
      !target?.closest?.(".popover") &&
      !target?.closest?.("[data-edit-trigger]")
    ) {
      editing = null;
    }
  }
</script>

<svelte:window
  onclick={onWindowClick}
  onkeydown={(e) => {
    if (e.key === "Escape") {
      showSnippets = false;
      editing = null;
      showSettings = false;
      showTableBuilder = false;
      showFind = false;
    }
  }}
/>

<div
  class="app"
  class:pill-soft={settings.pillStyle === "soft"}
  class:pill-outline={settings.pillStyle === "outline"}
  class:smooth-cursor={settings.smoothCursor}
  style={`${themeVars};--output-font:${fontCss(settings.outputFont)};--output-size:${settings.outputFontSize}px;--editor-size:${settings.editorFontSize}px;--editor-font:${fontCss(settings.editorFont)}`}
>
  <header class="bar">
    <span class="brand">MathMark</span>
    {#if !isMac}
      <button onclick={openFile}>Open</button>
      <button onclick={saveFile}>Save</button>
    {/if}
    <div class="modes" role="group" aria-label="View mode">
      {#each MODES as m}
        <button
          class:active={mode === m.id}
          title={`${m.label} view`}
          aria-label={`${m.label} view`}
          onclick={() => (mode = m.id)}
        >
          {@html m.icon}
        </button>
      {/each}
    </div>
    <span class="vsep"></span>
    <div class="snippets-wrap" role="presentation" onclick={(e) => e.stopPropagation()}>
      <button
        class="snippets-btn"
        class:active={showSnippets}
        onclick={() => (showSnippets = !showSnippets)}
      >
        Formulas ▾
      </button>
      {#if showSnippets}
        <FormulasPanel onInsert={insertSnippet} onClose={() => (showSnippets = false)} />
      {/if}
    </div>
    <span class="vsep"></span>
    <div class="fmt-group" role="toolbar" aria-label="Text formatting">
      <button class="fmt-btn" title="Bold (⌘B)" onclick={() => wrapFormat("**", "**", "bold")}><b>B</b></button>
      <button class="fmt-btn" title="Italic (⌘I)" onclick={() => wrapFormat("*", "*", "italic")}><i>I</i></button>
      <button class="fmt-btn" title="Underline" onclick={() => wrapFormat("<u>", "</u>", "text")}><u>U</u></button>
      <button class="fmt-btn" title="Strikethrough" onclick={() => wrapFormat("~~", "~~", "text")}><s>S</s></button>
      <button class="fmt-btn code-btn" title="Inline code" onclick={() => wrapFormat("`", "`", "code")}>&lt;/&gt;</button>
      <select
        class="fmt-select"
        title="Font size"
        aria-label="Font size"
        value=""
        onchange={(e) => {
          const v = Number(e.currentTarget.value);
          if (v > 0) applyFontSize(v);
          e.currentTarget.value = "";
        }}
      >
        <option value="">Size</option>
        {#each FONT_SIZES as size}
          <option value={size}>{size}px</option>
        {/each}
      </select>
    </div>
    <div class="fmt-group" role="toolbar" aria-label="Paragraph style">
      <button class="fmt-btn" title="Heading 1" onclick={() => toggleLinePrefix("# ", true)}>H1</button>
      <button class="fmt-btn" title="Heading 2" onclick={() => toggleLinePrefix("## ", true)}>H2</button>
      <button class="fmt-btn" title="Heading 3" onclick={() => toggleLinePrefix("### ", true)}>H3</button>
      <button class="fmt-btn" title="Bulleted list" onclick={() => toggleLinePrefix("- ")}>•</button>
      <button class="fmt-btn" title="Numbered list" onclick={() => toggleLinePrefix("1. ")}>1.</button>
      <button class="fmt-btn" title="Quote" onclick={() => toggleLinePrefix("> ")}>❝</button>
    </div>
    <div class="fmt-group" role="toolbar" aria-label="Text alignment">
      {#each ALIGN_BUTTONS as a}
        <button class="fmt-btn icon-btn" title={a.title} aria-label={a.title} onclick={() => setAlign(a.id)}>
          {@html a.icon}
        </button>
      {/each}
    </div>
    <button class="tool-btn" title="Create a table" onclick={() => (showTableBuilder = true)}>
      ▦ Table
    </button>
    <button
      class="tool-btn"
      title="Import TXT, CSV, DOCX, XLSX or PDF into the current document (⌘⇧I)"
      onclick={importIntoDocument}
    >
      ⇥ Import
    </button>
    <button
      class="tool-btn"
      class:active={showSidebar}
      title="Toggle file viewer"
      onclick={() => (showSidebar = !showSidebar)}
    >
      <svg viewBox="0 0 24 24" width="14" height="14"><path fill="currentColor" d="M3 5.5C3 4.7 3.7 4 4.5 4h4l2 2.5h9c.8 0 1.5.7 1.5 1.5v10c0 .8-.7 1.5-1.5 1.5h-15C3.7 19.5 3 18.8 3 18z"/></svg>
    </button>
    <span class="vsep"></span>
    <div class="font-controls" title="Output font">
      <FontPicker value={settings.outputFont} onChange={(v) => (settings.outputFont = v)} />
    </div>
    {#if !isMac}
      <button class="settings-btn" title="Settings" onclick={() => (showSettings = true)}>
        ⚙
      </button>
    {/if}
    <span class="path" class:dirty
      >{currentPath ?? "untitled.calc.md"}{dirty ? " ●" : ""}</span
    >
  </header>

  <div class="panes" class:dragging>
    {#if showSidebar}
      <aside class="sidebar" aria-label="File viewer">
        <FileTree root={sidebarRoot} onOpen={openPath} />
      </aside>
    {/if}
    {#if mode !== "sheet"}
      <div
        class="pane left"
        style={mode === "split" ? `flex: 0 0 ${settings.splitRatio * 100}%` : ""}
      >
        <Editor
          bind:this={editor}
          value={source}
          pills={projection.pills}
          diagnostics={projection.diagnostics}
          highlights={showFind ? findMatches.map((m) => ({ from: m.start, to: m.end })) : []}
          variables={projection.blocks
            .filter((b) => b.type === "definition")
            .map((b) => b.name)}
          {onInput}
          onCursor={(o) => (cursorOffset = o)}
        />
      </div>
    {/if}
    {#if mode === "split"}
      <div
        class="divider"
        role="slider"
        aria-label="Resize panes"
        aria-orientation="vertical"
        aria-valuemin="20"
        aria-valuemax="80"
        aria-valuenow={Math.round(settings.splitRatio * 100)}
        tabindex="0"
        onpointerdown={startResize}
        onkeydown={(e) => {
          if (e.key === "ArrowLeft") adjustSplit(-0.03);
          else if (e.key === "ArrowRight") adjustSplit(0.03);
        }}
      ></div>
    {/if}
    {#if mode !== "source"}
      <div class="pane right">
        <Preview
          {projection}
          showSubstituted={settings.showSubstituted}
          {onEditDefinition}
          {onEditCell}
          {onReplaceText}
        />
      </div>
    {/if}

    {#if showFind}
      <div class="find-bar" role="presentation" onclick={(e) => e.stopPropagation()}>
        <div class="find-row">
          <input
            bind:this={findInput}
            bind:value={findQuery}
            placeholder="Find…"
            spellcheck="false"
            oninput={onFindInput}
            onkeydown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                jumpToMatch(e.shiftKey ? -1 : 1);
              } else if (e.key === "Escape") {
                e.preventDefault();
                closeFind();
              }
            }}
          />
          <span class="find-count">
            {findMatches.length ? `${findIndex + 1}/${findMatches.length}` : "0/0"}
          </span>
          <button
            type="button"
            class:on={findCase}
            title="Match case"
            onclick={() => (findCase = !findCase)}
          >
            Aa
          </button>
          <button type="button" title="Previous (Shift+Enter)" onclick={() => jumpToMatch(-1)}>↑</button>
          <button type="button" title="Next (Enter)" onclick={() => jumpToMatch(1)}>↓</button>
          <button type="button" title="Close (Esc)" onclick={closeFind}>✕</button>
        </div>
        <div class="find-row">
          <input
            bind:value={findReplace}
            placeholder="Replace…"
            spellcheck="false"
            onkeydown={(e) => {
              if (e.key === "Enter") {
                e.preventDefault();
                replaceCurrent();
              } else if (e.key === "Escape") {
                e.preventDefault();
                closeFind();
              }
            }}
          />
          <button type="button" title="Replace current" onclick={replaceCurrent}>Replace</button>
          <button type="button" title="Replace all" onclick={replaceAll}>All</button>
        </div>
      </div>
    {/if}
  </div>

  {#if editing}
    <div
      class="popover"
      class:wide={editing.kind === "text"}
      role="dialog"
      aria-label="Edit"
      tabindex="-1"
      style={`left:${editing.x}px;top:${editing.y}px`}
      onclick={(e) => e.stopPropagation()}
      onkeydown={() => {}}
    >
      <div class="pop-title">
        Edit <code>{editing.name}</code>
        {#if editing.kind === "text"}<span class="pop-kind">text</span>{/if}
        {#if editing.kind === "literal"}<span class="pop-kind">value or =formula</span>{/if}
      </div>
      <textarea
        bind:value={editing.text}
        rows={editing.kind === "text" ? 4 : 3}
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

  {#if showTableBuilder}
    <TableBuilder
      onInsert={insertTableMarkdown}
      onClose={() => (showTableBuilder = false)}
    />
  {/if}
</div>

<style>
  :global(html, body, #app) {
    height: 100%;
    margin: 0;
  }
  :global(button) {
    color: inherit;
  }
  :global(input),
  :global(select),
  :global(textarea) {
    color: inherit;
  }
  .app {
    --bg: #f5f6f8;
    --panel: #ffffff;
    --panel-alt: #fafafa;
    --border: #d8dde6;
    --border-soft: #eef1f6;
    --text: #1a1a1a;
    --muted: #64748b;
    --hover: #f0f2f5;
    --hover-soft: #f2f6ff;
    --input-bg: #ffffff;
    --menu-bg: #ffffff;
    --table-head-bg: #f8fafc;
    --table-group-bg: #eef2ff;
    --table-zebra: #fbfcfe;
    --table-hover: #f4f7ff;
    --table-edit-hover: #eaf1ff;
    --result-color: #0b5e2e;
    --accent-fg: #ffffff;
    --warning: #b45309;
    --error-bg: #fff0f0;
    --error-text: #991b1b;
    --error-border: #f0c0c0;
    --find-match: #fde68a;
    --plot-text: var(--muted);
    --plot-axis: var(--muted);
    --plot-tick: var(--border);
    --plot-line: var(--accent);
    --plot-dot: var(--accent);
    display: flex;
    flex-direction: column;
    height: 100vh;
    font-family: system-ui, -apple-system, sans-serif;
    background: var(--bg);
    color: var(--text);
  }
  .bar {
    display: flex;
    align-items: center;
    gap: 0.45rem;
    padding: 0.45rem 0.8rem;
    border-bottom: 1px solid var(--border);
    background: var(--panel-alt);
    flex-wrap: wrap;
  }
  .brand {
    font-weight: 700;
    margin-right: 0.25rem;
    letter-spacing: -0.01em;
  }
  .vsep {
    width: 1px;
    height: 18px;
    background: var(--border);
    flex: none;
  }
  .modes {
    display: flex;
    border: 1px solid var(--border);
    border-radius: 6px;
    overflow: hidden;
  }
  .modes button {
    border: none;
    border-radius: 0;
    background: var(--panel);
    padding: 5px 10px;
    display: inline-flex;
    align-items: center;
    justify-content: center;
    color: var(--muted);
  }
  .modes button :global(svg) {
    display: block;
  }
  .modes button + button {
    border-left: 1px solid var(--border);
  }
  .modes button:hover {
    background: var(--hover);
  }
  .modes button.active,
  .modes button.active:hover {
    background: var(--accent);
    color: var(--accent-fg);
  }
  .snippets-wrap {
    position: relative;
  }
  .snippets-btn.active {
    background: var(--hover-soft);
    border-color: var(--accent);
  }
  .tool-btn,
  .snippets-btn,
  .settings-btn,
  .bar > button {
    font-size: 12.5px;
    padding: 4px 9px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--panel);
    color: var(--text);
    cursor: pointer;
  }
  .tool-btn:hover,
  .snippets-btn:hover,
  .settings-btn:hover,
  .bar > button:hover {
    background: var(--hover);
  }
  .font-controls {
    display: flex;
    align-items: center;
    gap: 5px;
  }
  .tool-btn :global(svg) {
    display: block;
  }
  .tool-btn.active {
    background: var(--hover-soft);
    border-color: var(--accent, #2563eb);
  }

  .fmt-group {
    display: inline-flex;
    align-items: center;
    gap: 1px;
    padding: 2px;
    border: 1px solid var(--border);
    border-radius: 6px;
    background: var(--panel);
  }
  .fmt-btn {
    min-width: 24px;
    height: 24px;
    padding: 0 5px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--text);
    font-size: 12px;
    line-height: 1;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
    justify-content: center;
  }
  .fmt-btn:hover {
    background: var(--hover);
  }
  .fmt-btn.icon-btn :global(svg) {
    display: block;
  }
  .fmt-btn.code-btn {
    font-family: ui-monospace, monospace;
    font-size: 10.5px;
  }
  .fmt-select {
    height: 24px;
    max-width: 66px;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: var(--text);
    font-size: 11.5px;
    padding: 0 2px;
    cursor: pointer;
  }
  .fmt-select:hover {
    background: var(--hover);
  }
  .path {
    margin-left: auto;
    color: var(--muted);
    font-size: 12.5px;
    font-family: ui-monospace, monospace;
    white-space: nowrap;
  }
  .path.dirty {
    color: var(--warning);
  }
  .panes {
    flex: 1;
    display: flex;
    min-height: 0;
    position: relative;
  }
  .sidebar {
    flex: 0 0 230px;
    min-width: 0;
    overflow: hidden;
    border-right: 1px solid var(--border);
    background: var(--panel-alt);
  }
  .pane {
    flex: 1 1 0;
    min-width: 0;
    overflow: hidden;
    background: var(--panel);
  }
  .pane.left {
    border-right: none;
  }
  .pane.right {
    overflow: auto;
    border-left: 1px solid var(--border);
  }
  .divider {
    flex: 0 0 6px;
    cursor: col-resize;
    background: transparent;
    position: relative;
    z-index: 5;
    margin: 0 -3px;
  }
  .divider::after {
    content: "";
    position: absolute;
    top: 0;
    bottom: 0;
    left: 2px;
    width: 2px;
    background: transparent;
    transition: background 0.12s;
  }
  .divider:hover::after,
  .dragging .divider::after {
    background: var(--accent);
  }
  .dragging {
    cursor: col-resize;
    user-select: none;
  }
  .find-bar {
    position: absolute;
    top: 8px;
    right: 18px;
    z-index: 130;
    display: flex;
    flex-direction: column;
    gap: 3px;
    background: var(--panel);
    border: 1px solid var(--border);
    border-radius: 8px;
    box-shadow: 0 6px 22px rgba(15, 23, 42, 0.18);
    padding: 4px 5px;
    min-width: 300px;
  }
  .find-row {
    display: flex;
    align-items: center;
    gap: 3px;
  }
  .find-row input {
    flex: 1;
    width: 160px;
    border: none;
    outline: none;
    background: transparent;
    color: var(--text);
    font-size: 13px;
    padding: 3px 5px;
  }
  .find-row + .find-row {
    border-top: 1px solid var(--border-soft, #eee);
    padding-top: 3px;
  }
  .find-count {
    font-size: 11px;
    color: var(--muted);
    font-family: ui-monospace, monospace;
    min-width: 34px;
    text-align: center;
  }
  .find-bar button {
    border: none;
    background: none;
    color: var(--text);
    cursor: pointer;
    padding: 3px 6px;
    border-radius: 4px;
    font-size: 12px;
  }
  .find-bar button:hover {
    background: var(--hover);
  }
  .find-bar button.on {
    background: var(--accent);
    color: var(--accent-fg);
    font-weight: 700;
  }
  .popover {
    position: fixed;
    z-index: 200;
    background: var(--panel);
    color: var(--text);
    border: 1px solid var(--border);
    border-radius: 9px;
    box-shadow: 0 10px 34px rgba(0, 0, 0, 0.22);
    padding: 10px;
    min-width: 300px;
    max-width: min(560px, calc(100vw - 20px));
  }
  .popover.wide {
    width: min(520px, calc(100vw - 20px));
  }
  .pop-title {
    font-size: 12.5px;
    margin-bottom: 6px;
    color: var(--muted);
    display: flex;
    align-items: center;
    gap: 6px;
  }
  .pop-title code {
    color: var(--text);
    background: var(--panel-alt);
    padding: 1px 5px;
    border-radius: 4px;
    font-family: ui-monospace, monospace;
  }
  .pop-kind {
    margin-left: auto;
    font-size: 11px;
    color: var(--muted);
  }
  .popover textarea {
    width: 100%;
    box-sizing: border-box;
    font-family: ui-monospace, monospace;
    font-size: 13px;
    border: 1px solid var(--border);
    border-radius: 5px;
    padding: 6px;
    resize: vertical;
    background: var(--input-bg);
    color: var(--text);
  }
  .pop-actions {
    display: flex;
    gap: 6px;
    align-items: center;
    justify-content: flex-end;
    margin-top: 8px;
  }
  .pop-hint {
    margin-right: auto;
    color: var(--muted);
    font-size: 11px;
    font-family: ui-monospace, monospace;
  }
  .pop-actions button {
    padding: 4px 11px;
    border: 1px solid var(--border);
    border-radius: 5px;
    background: var(--panel);
    color: var(--text);
    cursor: pointer;
    font-size: 12.5px;
  }
  .pop-actions button.primary {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-fg);
  }
  .pop-actions button.primary:hover {
    filter: brightness(0.94);
  }
  .app.smooth-cursor :global(.cm-editor .cm-cursor) {
    transition:
      left 80ms ease-out,
      top 80ms ease-out;
  }
  :global(.katex) {
    overflow: visible;
    padding: 0 0.04em;
  }
</style>

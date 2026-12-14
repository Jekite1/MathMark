<script lang="ts">
  import { onMount } from "svelte";
  import {
    EditorState,
    Prec,
    StateEffect,
    StateField,
    RangeSetBuilder,
  } from "@codemirror/state";
  import { EditorView, Decoration, keymap, type DecorationSet } from "@codemirror/view";
  import { basicSetup } from "codemirror";
  import { markdown } from "@codemirror/lang-markdown";
  import {
    autocompletion,
    acceptCompletion,
    completionStatus,
    moveCompletionSelection,
    type CompletionContext,
  } from "@codemirror/autocomplete";
  import {
    cursorLineBoundaryBackward,
    cursorLineBoundaryForward,
    cursorPageDown,
    cursorPageUp,
    indentLess,
    selectLineBoundaryBackward,
    selectLineBoundaryForward,
  } from "@codemirror/commands";
  import { quickPills, FUNCTIONS, UNITS } from "./pills";
  import type { Pill, Diagnostic } from "./types";

  interface Props {
    value?: string;
    pills?: Pill[];
    diagnostics?: Diagnostic[];
    variables?: string[];
    onInput?: (v: string) => void;
  }

  let {
    value = "",
    pills = [],
    diagnostics = [],
    variables = [],
    onInput = () => {},
  }: Props = $props();

  const COMMANDS = ["@plot", "@table", "@calc"];

  // Shared mutable state read by the decoration field and completion source.
  const live = {
    variables: [] as string[],
    diagnostics: [] as Diagnostic[],
  };

  function mathmarkCompletions(context: CompletionContext) {
    const word = context.matchBefore(/[\w@°]*/);
    if (!word || (word.from === word.to && !context.explicit)) return null;
    const from = word.from;
    const options = [
      ...FUNCTIONS.map((f) => ({
        label: f,
        type: "function" as const,
        apply: `${f}()`,
        boost: 2,
      })),
      ...live.variables.map((v) => ({
        label: v,
        type: "variable" as const,
        apply: v,
        boost: 3,
      })),
      ...COMMANDS.map((c) => ({ label: c, type: "keyword" as const, apply: c })),
      ...UNITS.map((u) => ({ label: u, type: "keyword" as const, apply: u })),
    ];
    return { from, options, validFor: /^[\w@°]*$/ };
  }

  let container: HTMLDivElement;
  let view: EditorView;
  let menu = $state<{ x: number; y: number } | null>(null);

  const refreshDecorations = StateEffect.define<null>();

  function buildDecorations(doc: string, ds: Diagnostic[]): DecorationSet {
    const ps = quickPills(doc, live.variables);
    const ranges: { from: number; to: number; deco: Decoration }[] = [];
    const len = doc.length;
    for (const p of ps) {
      const from = Math.max(0, Math.min(len, p.start));
      const to = Math.max(from, Math.min(len, p.end));
      if (to > from) {
        ranges.push({
          from,
          to,
          deco: Decoration.mark({ class: `pill-${p.kind}` }),
        });
      }
    }
    for (const d of ds) {
      const from = Math.max(0, Math.min(len, d.start));
      const to = Math.max(from, Math.min(len, d.end));
      if (to > from) {
        ranges.push({
          from,
          to,
          deco: Decoration.mark({ class: "cm-error" }),
        });
      }
    }
    ranges.sort((a, b) => a.from - b.from || a.to - b.to);
    const builder = new RangeSetBuilder<Decoration>();
    for (const r of ranges) builder.add(r.from, r.to, r.deco);
    return builder.finish();
  }

  // Pills are recomputed inside the editor transaction itself, so badges
  // change on the same frame as the typed text with zero debounce lag.
  const decoField = StateField.define<DecorationSet>({
    create: () => Decoration.none,
    update(deco, tr) {
      let rebuild = tr.docChanged;
      for (const e of tr.effects) {
        if (e.is(refreshDecorations)) rebuild = true;
      }
      if (rebuild) {
        return buildDecorations(tr.newDoc.toString(), live.diagnostics);
      }
      return deco.map(tr.changes);
    },
    provide: (f) => EditorView.decorations.from(f),
  });

  function refresh() {
    if (view) view.dispatch({ effects: refreshDecorations.of(null) });
  }

  /** Insert text at the current cursor, replacing the selection. */
  export function insertText(text: string) {
    if (!view) return;
    const { from, to } = view.state.selection.main;
    view.dispatch({
      changes: { from, to, insert: text },
      selection: { anchor: from + text.length },
      scrollIntoView: true,
    });
    view.focus();
  }

  export function focus() {
    view?.focus();
  }

  /** Select and scroll to an offset range (used by the search bar). */
  export function gotoOffset(start: number, end = start) {
    if (!view) return;
    const len = view.state.doc.length;
    const from = Math.max(0, Math.min(len, start));
    const to = Math.max(from, Math.min(len, end));
    view.dispatch({
      selection: { anchor: from, head: to },
      scrollIntoView: true,
    });
    view.focus();
  }

  function insertSpaces(v: EditorView): boolean {
    const { from, to } = v.state.selection.main;
    v.dispatch({
      changes: { from, to, insert: "  " },
      selection: { anchor: from + 2 },
    });
    return true;
  }

  const always = (cmd: (v: EditorView) => boolean) => (v: EditorView) => {
    cmd(v);
    return true;
  };

  const mathKeymap = Prec.high(
    keymap.of([
      {
        key: "Tab",
        run: (v) => {
          if (completionStatus(v.state) === "active") {
            return moveCompletionSelection(true)(v);
          }
          return insertSpaces(v);
        },
      },
      {
        key: "Shift-Tab",
        run: (v) => {
          if (completionStatus(v.state) === "active") {
            return moveCompletionSelection(false)(v);
          }
          return indentLess(v);
        },
      },
      { key: "Enter", run: (v) => acceptCompletion(v) || false },
      {
        key: "ArrowDown",
        run: (v) => {
          if (completionStatus(v.state) === "active") {
            return moveCompletionSelection(true)(v);
          }
          return false;
        },
      },
      {
        key: "ArrowUp",
        run: (v) => {
          if (completionStatus(v.state) === "active") {
            return moveCompletionSelection(false)(v);
          }
          return false;
        },
      },
      {
        key: "PageDown",
        run: (v) => {
          if (completionStatus(v.state) === "active") {
            return moveCompletionSelection(true, "page")(v);
          }
          return always(cursorPageDown)(v);
        },
      },
      {
        key: "PageUp",
        run: (v) => {
          if (completionStatus(v.state) === "active") {
            return moveCompletionSelection(false, "page")(v);
          }
          return always(cursorPageUp)(v);
        },
      },
      { key: "Home", run: always(cursorLineBoundaryBackward) },
      { key: "End", run: always(cursorLineBoundaryForward) },
      { key: "Shift-Home", run: always(selectLineBoundaryBackward) },
      { key: "Shift-End", run: always(selectLineBoundaryForward) },
    ]),
  );

  function selectedRange() {
    const { from, to } = view.state.selection.main;
    return { from, to, text: view.state.sliceDoc(from, to) };
  }

  function cut() {
    const { from, to, text } = selectedRange();
    navigator.clipboard.writeText(text);
    view.dispatch({ changes: { from, to, insert: "" } });
    menu = null;
  }

  function copy() {
    navigator.clipboard.writeText(selectedRange().text);
    menu = null;
  }

  async function paste() {
    try {
      const text = await navigator.clipboard.readText();
      const { from, to } = view.state.selection.main;
      view.dispatch({ changes: { from, to, insert: text } });
    } catch {
      // clipboard read may be unavailable; fall back to the native paste.
    }
    menu = null;
  }

  function selectAll() {
    view.dispatch({ selection: { anchor: 0, head: view.state.doc.length } });
    menu = null;
  }

  function wrapInCodeSpan() {
    const { from, to, text } = selectedRange();
    view.dispatch({ changes: { from, to, insert: `\`${text}\`` } });
    menu = null;
  }

  onMount(() => {
    const updateListener = EditorView.updateListener.of((update) => {
      if (update.docChanged) onInput(update.state.doc.toString());
    });

    const contextMenu = EditorView.domEventHandlers({
      contextmenu(event) {
        event.preventDefault();
        menu = { x: event.clientX, y: event.clientY };
        return true;
      },
    });

    // Smart backtick pairing: outside code inserts a pair with the cursor
    // between; inside code closes with a single backtick; selection wraps.
    const backtickPairing = EditorView.inputHandler.of((v, from, to, text) => {
      if (text !== "`") return false;
      if (from !== to) {
        const selected = v.state.sliceDoc(from, to);
        v.dispatch({
          changes: { from, to, insert: `\`${selected}\`` },
          selection: { anchor: from + 1, head: to + 1 },
        });
        return true;
      }
      const line = v.state.doc.lineAt(from);
      const before = v.state.sliceDoc(line.from, from);
      const next = v.state.sliceDoc(from, from + 1);
      if (next === "`") {
        v.dispatch({ selection: { anchor: from + 1 } });
        return true;
      }
      const ticks = (before.match(/`/g) ?? []).length;
      if (before.endsWith("``") || ticks % 2 === 1) {
        v.dispatch({
          changes: { from, to, insert: "`" },
          selection: { anchor: from + 1 },
        });
      } else {
        v.dispatch({
          changes: { from, to, insert: "``" },
          selection: { anchor: from + 1 },
        });
      }
      return true;
    });

    view = new EditorView({
      parent: container,
      state: EditorState.create({
        doc: value,
        extensions: [
          basicSetup,
          markdown(),
          autocompletion({ override: [mathmarkCompletions] }),
          mathKeymap,
          updateListener,
          contextMenu,
          backtickPairing,
          decoField,
        ],
      }),
    });

    live.variables = variables;
    live.diagnostics = diagnostics;
    refresh();
  });

  $effect(() => {
    live.variables = variables;
    if (view) refresh();
  });

  $effect(() => {
    live.diagnostics = diagnostics;
    if (view) refresh();
  });

  $effect(() => {
    if (view && view.state.doc.toString() !== value) {
      const { from, to } = view.state.selection.main;
      const len = view.state.doc.length;
      view.dispatch({
        changes: { from: 0, to: len, insert: value },
        selection: { anchor: Math.min(from, value.length), head: Math.min(to, value.length) },
      });
    }
  });

  $effect(() => {
    // Rust also sends pills; they are only a fallback for hydration.
    if (view && pills.length === 0) refresh();
  });
</script>

<svelte:window
  onclick={() => (menu = null)}
  onkeydown={(e) => {
    if (e.key === "Escape") menu = null;
  }}
/>

<div class="editor" bind:this={container}></div>

{#if menu}
  <div class="ctx-menu" style={`left:${menu.x}px;top:${menu.y}px`}>
    <button onclick={cut}>Cut</button>
    <button onclick={copy}>Copy</button>
    <button onclick={paste}>Paste</button>
    <button onclick={selectAll}>Select All</button>
    <div class="sep"></div>
    <button onclick={wrapInCodeSpan}>Wrap in code span</button>
  </div>
{/if}

<style>
  .editor {
    height: 100%;
    overflow: hidden;
  }
  .editor :global(.cm-editor) {
    height: 100%;
    font-size: var(--editor-size, 14px);
  }
  .editor :global(.cm-scroller) {
    font-family: var(--editor-font, ui-monospace, "SF Mono", Menlo, monospace);
    line-height: 1.75;
  }
  .editor :global(.cm-content) {
    padding: 4px 0;
  }
  /* Logical token styling: semantic tokens become chips (Numbers-like),
     operators/punctuation stay plain so equation structure is readable. */
  .editor :global(.pill-variable),
  .editor :global(.pill-function),
  .editor :global(.pill-unit),
  .editor :global(.pill-cellref),
  .editor :global(.pill-string) {
    border-radius: 6px;
    padding: 1px 7px;
    margin: 0 2px;
    font-weight: 600;
    box-decoration-break: clone;
    -webkit-box-decoration-break: clone;
    transition:
      background 0.12s,
      border-color 0.12s;
  }
  .editor :global(.pill-number) {
    color: #1d4ed8;
    font-weight: 600;
    padding: 0 2px;
  }
  .editor :global(.pill-operator) {
    color: #475569;
    font-weight: 700;
    padding: 0 2px;
  }
  .editor :global(.pill-punct) {
    color: #7b8794;
    font-weight: 600;
  }
  .editor :global(.pill-variable) {
    background: #ede9fe;
    color: #5b21b6;
    border: 1px solid #d4c9fb;
    box-shadow: 0 1px 2px rgba(124, 58, 237, 0.12);
  }
  .editor :global(.pill-function) {
    background: #fce7f3;
    color: #9d174d;
    border: 1px solid #f7c1de;
    box-shadow: 0 1px 2px rgba(219, 39, 119, 0.12);
  }
  .editor :global(.pill-unit) {
    background: #ddf5e9;
    color: #065f46;
    border: 1px solid #a7ebcc;
    box-shadow: 0 1px 2px rgba(5, 150, 105, 0.12);
  }
  .editor :global(.pill-cellref) {
    background: #ffedd5;
    color: #9a3412;
    border: 1px solid #fcc78e;
    box-shadow: 0 1px 2px rgba(234, 88, 12, 0.12);
  }
  .editor :global(.pill-string) {
    background: #fef3c7;
    color: #92400e;
    border: 1px solid #f9d878;
    box-shadow: 0 1px 2px rgba(217, 119, 6, 0.12);
  }
  /* Soft pill style: quieter pastel chips, no shadows */
  :global(.pill-soft .cm-editor .pill-variable),
  :global(.pill-soft .cm-editor .pill-function),
  :global(.pill-soft .cm-editor .pill-unit),
  :global(.pill-soft .cm-editor .pill-cellref),
  :global(.pill-soft .cm-editor .pill-string) {
    box-shadow: none;
    border-color: transparent;
    font-weight: 500;
  }
  :global(.pill-soft .cm-editor .pill-variable) {
    background: #f1eefc;
  }
  :global(.pill-soft .cm-editor .pill-function) {
    background: #fdeef6;
  }
  :global(.pill-soft .cm-editor .pill-unit) {
    background: #e8f8f0;
  }
  :global(.pill-soft .cm-editor .pill-cellref) {
    background: #fff3e6;
  }
  :global(.pill-soft .cm-editor .pill-string) {
    background: #fef7e3;
  }
  :global(.pill-soft .cm-editor .pill-number) {
    color: #2563eb;
  }
  /* Outline pill style: transparent chips with colored outlines */
  :global(.pill-outline .cm-editor .pill-variable),
  :global(.pill-outline .cm-editor .pill-function),
  :global(.pill-outline .cm-editor .pill-unit),
  :global(.pill-outline .cm-editor .pill-cellref),
  :global(.pill-outline .cm-editor .pill-string) {
    background: transparent;
    box-shadow: none;
  }
  :global(.theme-dark .pill-number) {
    color: #7dd3fc;
  }
  :global(.theme-dark .pill-operator) {
    color: #cbd5e1;
  }
  :global(.theme-dark .pill-punct) {
    color: #94a3b8;
  }
  :global(.theme-dark .pill-variable) {
    background: #2e2a4a;
    color: #d8ccff;
    border-color: #4c4380;
  }
  :global(.theme-dark .pill-function) {
    background: #45233a;
    color: #ffd0e8;
    border-color: #7a3b62;
  }
  :global(.theme-dark .pill-unit) {
    background: #173a2c;
    color: #a7f3d0;
    border-color: #2d6b50;
  }
  :global(.theme-dark .pill-cellref) {
    background: #452c15;
    color: #fed7aa;
    border-color: #7c4a1e;
  }
  :global(.theme-dark .pill-string) {
    background: #40341a;
    color: #fde68a;
    border-color: #786127;
  }
  .editor :global(.cm-error) {
    text-decoration: underline wavy #e11;
    text-decoration-skip-ink: none;
  }
  .ctx-menu {
    position: fixed;
    z-index: 100;
    background: var(--menu-bg, #fff);
    border: 1px solid var(--border, #ccc);
    border-radius: 6px;
    box-shadow: 0 4px 16px rgba(0, 0, 0, 0.12);
    padding: 4px;
    display: flex;
    flex-direction: column;
    min-width: 170px;
  }
  .ctx-menu button {
    border: none;
    background: none;
    text-align: left;
    padding: 5px 12px;
    border-radius: 4px;
    cursor: pointer;
    font-size: 13px;
    font-family: system-ui, sans-serif;
    color: inherit;
  }
  .ctx-menu button:hover {
    background: var(--hover, #f0f0f0);
  }
  .ctx-menu .sep {
    height: 1px;
    background: var(--border, #eee);
    margin: 4px 0;
  }
</style>

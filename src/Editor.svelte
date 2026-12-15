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
  import { HighlightStyle, syntaxHighlighting } from "@codemirror/language";
  import { tags } from "@lezer/highlight";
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
    highlights?: { from: number; to: number }[];
    onInput?: (v: string) => void;
    onCursor?: (offset: number) => void;
  }

  let {
    value = "",
    pills = [],
    diagnostics = [],
    variables = [],
    highlights = [],
    onInput = () => {},
    onCursor = () => {},
  }: Props = $props();

  const COMMANDS = ["@plot", "@table", "@calc"];

  // Theme-driven markdown highlighting. The default CodeMirror light palette
  // is unreadable on dark backgrounds, so every token reads its color from
  // the active theme variables (checked by scripts/contrast-check.mjs).
  const mathHighlight = HighlightStyle.define([
    { tag: [tags.keyword, tags.operatorKeyword, tags.controlKeyword], color: "var(--syntax-keyword)" },
    { tag: [tags.string, tags.special(tags.string)], color: "var(--syntax-string)" },
    { tag: [tags.heading, tags.heading1, tags.heading2, tags.heading3], color: "var(--syntax-heading)", fontWeight: "700" },
    { tag: [tags.link, tags.url], color: "var(--syntax-link)", textDecoration: "underline" },
    { tag: [tags.emphasis], fontStyle: "italic" },
    { tag: [tags.strong], fontWeight: "700" },
    { tag: [tags.monospace, tags.comment, tags.quote, tags.meta], color: "var(--syntax-comment)" },
    { tag: [tags.processingInstruction, tags.contentSeparator, tags.list], color: "var(--syntax-markup)" },
    { tag: [tags.number, tags.bool, tags.atom], color: "var(--syntax-number)" },
    { tag: [tags.tagName, tags.attributeName], color: "var(--syntax-tag)" },
  ]);

  // Shared mutable state read by the decoration field and completion source.
  const live = {
    variables: [] as string[],
    diagnostics: [] as Diagnostic[],
    highlights: [] as { from: number; to: number }[],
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
    const push = (from0: number, to0: number, deco: Decoration) => {
      const from = Math.max(0, Math.min(len, from0));
      const to = Math.max(from, Math.min(len, to0));
      if (to > from) ranges.push({ from, to, deco });
    };
    for (const p of ps) {
      push(p.start, p.end, Decoration.mark({ class: `pill-${p.kind}` }));
    }
    for (const h of live.highlights) {
      push(h.from, h.to, Decoration.mark({ class: "cm-find-match" }));
    }
    for (const d of ds) {
      push(d.start, d.end, Decoration.mark({ class: "cm-error" }));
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

  /** Wrap the current selection (or insert a placeholder) with markers. */
  export function formatWrap(prefix: string, suffix: string, placeholder = "text") {
    if (!view) return;
    const { from, to } = view.state.selection.main;
    const text = view.state.sliceDoc(from, to);
    if (from === to) {
      const insert = `${prefix}${placeholder}${suffix}`;
      view.dispatch({
        changes: { from, to, insert },
        selection: { anchor: from + prefix.length, head: from + prefix.length + placeholder.length },
        scrollIntoView: true,
      });
    } else {
      view.dispatch({
        changes: { from, to, insert: `${prefix}${text}${suffix}` },
        selection: {
          anchor: from + prefix.length,
          head: from + prefix.length + text.length,
        },
        scrollIntoView: true,
      });
    }
    view.focus();
  }

  /** Return the current editor selection (character offsets + text). */
  export function getSelectedText() {
    if (!view) return { from: 0, to: 0, text: "" };
    const { from, to } = view.state.selection.main;
    return { from, to, text: view.state.sliceDoc(from, to) };
  }

  /** Cursor offset in the current document. */
  export function getCursor(): number {
    return view ? view.state.selection.main.head : 0;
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

  /** Replace a range with text (used by find/replace). */
  export function replaceRange(start: number, end: number, text: string) {
    if (!view) return;
    const len = view.state.doc.length;
    const from = Math.max(0, Math.min(len, start));
    const to = Math.max(from, Math.min(len, end));
    view.dispatch({
      changes: { from, to, insert: text },
      selection: { anchor: from + text.length },
      scrollIntoView: true,
    });
    view.focus();
  }

  /** Replace the current selection with text. */
  export function replaceSelection(text: string) {
    if (!view) return;
    const { from, to } = view.state.selection.main;
    view.dispatch({
      changes: { from, to, insert: text },
      selection: { anchor: from + text.length },
    });
    view.focus();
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
      { key: "Mod-b", run: (v) => wrapSelectionOn(v, "**") },
      { key: "Mod-i", run: (v) => wrapSelectionOn(v, "*") },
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
    wrapSelection("`");
  }

  function wrapBold() {
    wrapSelection("**");
  }

  function wrapItalic() {
    wrapSelection("*");
  }

  function wrapSelection(marker: string) {
    wrapSelectionOn(view, marker);
    menu = null;
  }

  function wrapSelectionOn(v: EditorView, marker: string): boolean {
    const { from, to } = v.state.selection.main;
    const text = v.state.sliceDoc(from, to);
    v.dispatch({ changes: { from, to, insert: `${marker}${text}${marker}` } });
    v.dispatch({
      selection: {
        anchor: from + marker.length,
        head: from + marker.length + text.length,
      },
    });
    return true;
  }

  onMount(() => {
    const updateListener = EditorView.updateListener.of((update) => {
      if (update.docChanged) onInput(update.state.doc.toString());
      if (update.selectionSet || update.docChanged) onCursor(update.state.selection.main.head);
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
          Prec.high(syntaxHighlighting(mathHighlight)),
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
    live.highlights = highlights;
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
    live.highlights = highlights;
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
    <button onclick={wrapBold}>Bold <span class="kbd">⌘B</span></button>
    <button onclick={wrapItalic}>Italic <span class="kbd">⌘I</span></button>
    <button onclick={wrapInCodeSpan}>Inline code</button>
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
    background: var(--editor-bg, #fff);
    color: var(--editor-text, #1a1a1a);
  }
  .editor :global(.cm-scroller) {
    font-family: var(--editor-font, ui-monospace, "SF Mono", Menlo, monospace);
    line-height: 1.75;
  }
  .editor :global(.cm-content) {
    padding: 4px 0;
  }
  .editor :global(.cm-gutters) {
    background: var(--editor-gutter, #f2f4f7);
    color: var(--editor-gutter-text, #8a94a6);
    border-right-color: var(--border, #e5e7eb);
  }
  .editor :global(.cm-activeLine) {
    background: var(--editor-active, #f2f6ff);
  }
  .editor :global(.cm-activeLineGutter) {
    background: var(--editor-active, #f2f6ff);
  }
  .editor :global(.cm-selectionBackground),
  .editor :global(.cm-content ::selection) {
    background: var(--editor-selection, #d5e2fb) !important;
  }
  .editor :global(.cm-cursor) {
    border-left-color: var(--editor-text, #1a1a1a);
  }
  .editor :global(.cm-tooltip) {
    background: var(--menu-bg, #fff);
    border-color: var(--border, #e5e7eb);
    color: var(--text, #1a1a1a);
  }
  .editor :global(.cm-tooltip-autocomplete > ul > li[aria-selected]) {
    background: var(--editor-selection, #d5e2fb);
    color: var(--editor-text, #1a1a1a);
  }
  /* Logical token styling (Numbers-like): structured tokens become quiet
     chips; numbers, operators and punctuation stay plain so the structure of
     an equation is immediately readable. */
  .editor :global(.pill-variable),
  .editor :global(.pill-function),
  .editor :global(.pill-unit),
  .editor :global(.pill-cellref),
  .editor :global(.pill-string) {
    border-radius: 4px;
    padding: 0.5px 6px;
    margin: 0 1px;
    box-decoration-break: clone;
    -webkit-box-decoration-break: clone;
    transition:
      background 0.12s,
      border-color 0.12s;
  }
  .editor :global(.pill-number) {
    color: var(--pill-number, #0f172a);
    font-weight: 600;
  }
  .editor :global(.pill-operator) {
    color: var(--pill-operator, #94a3b8);
    font-weight: 500;
  }
  .editor :global(.pill-punct) {
    color: var(--pill-punct, #cbd5e1);
  }
  .editor :global(.pill-variable) {
    background: var(--pill-variable-bg, #f4f6fb);
    color: var(--pill-variable-fg, #1e293b);
    border: 1px solid var(--pill-variable-border, #d8deea);
  }
  .editor :global(.pill-function) {
    background: var(--pill-function-bg, #eef4ff);
    color: var(--pill-function-fg, #1d4ed8);
    border: 1px solid var(--pill-function-border, #c7dbff);
    font-weight: 600;
  }
  .editor :global(.pill-unit) {
    background: var(--pill-unit-bg, #eefaf2);
    color: var(--pill-unit-fg, #047857);
    border: 1px solid var(--pill-unit-border, #c9ecd6);
    font-weight: 600;
  }
  .editor :global(.pill-cellref) {
    background: var(--pill-cellref-bg, #fff6ec);
    color: var(--pill-cellref-fg, #b45309);
    border: 1px solid var(--pill-cellref-border, #f7d9b5);
    font-weight: 600;
  }
  .editor :global(.pill-string) {
    background: var(--pill-string-bg, #fffbea);
    color: var(--pill-string-fg, #a16207);
    border: 1px solid var(--pill-string-border, #f5e7b8);
  }
  /* Soft pill style: no borders */
  :global(.pill-soft .cm-editor .pill-variable),
  :global(.pill-soft .cm-editor .pill-function),
  :global(.pill-soft .cm-editor .pill-unit),
  :global(.pill-soft .cm-editor .pill-cellref),
  :global(.pill-soft .cm-editor .pill-string) {
    border-color: transparent;
    font-weight: 500;
  }
  /* Outline pill style: transparent chips */
  :global(.pill-outline .cm-editor .pill-variable),
  :global(.pill-outline .cm-editor .pill-function),
  :global(.pill-outline .cm-editor .pill-unit),
  :global(.pill-outline .cm-editor .pill-cellref),
  :global(.pill-outline .cm-editor .pill-string) {
    background: transparent;
  }
  .editor :global(.cm-find-match) {
    background: var(--find-match, rgba(250, 204, 21, 0.35));
    border-radius: 2px;
  }
  .editor :global(.cm-error) {
    text-decoration: underline wavy var(--error-text, #991b1b);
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
    min-width: 180px;
    color: var(--text, #1a1a1a);
  }
  .ctx-menu .kbd {
    margin-left: 14px;
    color: var(--muted, #888);
    font-size: 11px;
    font-family: ui-monospace, monospace;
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

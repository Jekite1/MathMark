<script lang="ts">
  import { onMount } from "svelte";
  import {
    EditorState,
    StateEffect,
    StateField,
    RangeSetBuilder,
  } from "@codemirror/state";
  import { EditorView, Decoration, type DecorationSet } from "@codemirror/view";
  import { basicSetup } from "codemirror";
  import { markdown } from "@codemirror/lang-markdown";
  import { search } from "@codemirror/search";
  import { autocompletion, type CompletionContext } from "@codemirror/autocomplete";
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

  const FUNCTIONS = ["sqrt", "sin", "cos", "tan", "exp", "ln", "log", "abs"];
  const UNITS = [
    "m", "kg", "s", "A", "K", "mol", "cd", "g", "t", "km", "cm", "mm", "min",
    "h", "L", "N", "Pa", "kPa", "J", "W", "Hz",
  ];
  const COMMANDS = ["@plot", "@table", "@calc"];

  // Mutable holder the completion source reads at call time.
  const completionData = { variables: [] as string[] };

  function mathmarkCompletions(context: CompletionContext) {
    const word = context.matchBefore(/[\w@]*/);
    if (!word || (word.from === word.to && !context.explicit)) return null;
    const from = word.from;
    const options = [
      ...FUNCTIONS.map((f) => ({ label: f, type: "function" as const, apply: `${f}()` })),
      ...UNITS.map((u) => ({ label: u, type: "keyword" as const, apply: u })),
      ...COMMANDS.map((c) => ({ label: c, type: "keyword" as const, apply: c })),
      ...completionData.variables.map((v) => ({
        label: v,
        type: "variable" as const,
        apply: v,
      })),
    ];
    return { from, options, validFor: /^[\w@]*$/ };
  }

  let container: HTMLDivElement;
  let view: EditorView;
  let menu = $state<{ x: number; y: number } | null>(null);

  const setDecorations = StateEffect.define<DecorationSet>();

  const decoField = StateField.define<DecorationSet>({
    create: () => Decoration.none,
    update(deco, tr) {
      deco = deco.map(tr.changes);
      for (const e of tr.effects) {
        if (e.is(setDecorations)) deco = e.value;
      }
      return deco;
    },
    provide: (f) => EditorView.decorations.from(f),
  });

  function buildDecorations(ps: Pill[], ds: Diagnostic[]): DecorationSet {
    const builder = new RangeSetBuilder<Decoration>();
    for (const p of ps) {
      builder.add(p.start, p.end, Decoration.mark({ class: `pill-${p.kind}` }));
    }
    for (const d of ds) {
      if (d.end > d.start) {
        builder.add(d.start, d.end, Decoration.mark({ class: "cm-error" }));
      }
    }
    return builder.finish();
  }

  function applyDecorations() {
    if (view) {
      view.dispatch({
        effects: setDecorations.of(buildDecorations(pills, diagnostics)),
      });
    }
  }

  /** Insert text at the current cursor, replacing the selection. */
  export function insertText(text: string) {
    if (!view) return;
    const { from, to } = view.state.selection.main;
    view.dispatch({
      changes: { from, to, insert: text },
      selection: { anchor: from + text.length },
    });
    view.focus();
  }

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

    view = new EditorView({
      parent: container,
      state: EditorState.create({
        doc: value,
        extensions: [
          basicSetup,
          markdown(),
          search({ top: true }),
          autocompletion({ override: [mathmarkCompletions] }),
          updateListener,
          contextMenu,
          decoField,
        ],
      }),
    });

    applyDecorations();
  });

  $effect(() => {
    completionData.variables = variables;
  });

  $effect(() => {
    if (view) {
      applyDecorations();
      if (view.state.doc.toString() !== value) {
        view.dispatch({
          changes: { from: 0, to: view.state.doc.length, insert: value },
        });
      }
    }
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
  .editor :global(.pill-number),
  .editor :global(.pill-variable),
  .editor :global(.pill-function),
  .editor :global(.pill-unit),
  .editor :global(.pill-cellref),
  .editor :global(.pill-string) {
    border-radius: 999px;
    padding: 1px 6px;
    margin: 0 1px;
    font-weight: 600;
    box-decoration-break: clone;
    -webkit-box-decoration-break: clone;
  }
  .editor :global(.pill-number) {
    background: #dbeafe;
    color: #1e40af;
    border: 1px solid #93c5fd;
    box-shadow: 0 1px 1px rgba(37, 99, 235, 0.14);
  }
  .editor :global(.pill-variable) {
    background: #ede9fe;
    color: #5b21b6;
    border: 1px solid #c4b5fd;
    box-shadow: 0 1px 1px rgba(124, 58, 237, 0.14);
  }
  .editor :global(.pill-function) {
    background: #fce7f3;
    color: #9d174d;
    border: 1px solid #f9a8d4;
    box-shadow: 0 1px 1px rgba(219, 39, 119, 0.14);
  }
  .editor :global(.pill-unit) {
    background: #d1fae5;
    color: #065f46;
    border: 1px solid #6ee7b7;
    box-shadow: 0 1px 1px rgba(5, 150, 105, 0.14);
  }
  .editor :global(.pill-cellref) {
    background: #ffedd5;
    color: #9a3412;
    border: 1px solid #fdba74;
    box-shadow: 0 1px 1px rgba(234, 88, 12, 0.14);
  }
  .editor :global(.pill-string) {
    background: #fef3c7;
    color: #92400e;
    border: 1px solid #fcd34d;
    box-shadow: 0 1px 1px rgba(217, 119, 6, 0.14);
  }
  .editor :global(.pill-operator) {
    color: #475569;
    font-weight: 700;
  }
  .editor :global(.pill-punct) {
    color: #94a3b8;
  }
  .editor :global(.cm-error) {
    text-decoration: underline wavy #e11;
    text-decoration-skip-ink: none;
  }
  .ctx-menu {
    position: fixed;
    z-index: 100;
    background: #fff;
    border: 1px solid #ccc;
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
  }
  .ctx-menu button:hover {
    background: #f0f0f0;
  }
  .ctx-menu .sep {
    height: 1px;
    background: #eee;
    margin: 4px 0;
  }
</style>

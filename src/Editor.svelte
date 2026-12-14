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
  import type { Pill, Diagnostic } from "./types";

  interface Props {
    value?: string;
    pills?: Pill[];
    diagnostics?: Diagnostic[];
    onInput?: (v: string) => void;
  }

  let { value = "", pills = [], diagnostics = [], onInput = () => {} }: Props =
    $props();

  let container: HTMLDivElement;
  let view: EditorView;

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

  // Note: spans are byte offsets; they coincide with CodeMirror character
  // positions for ASCII and will be converted for Unicode later.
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

  onMount(() => {
    const updateListener = EditorView.updateListener.of((update) => {
      if (update.docChanged) onInput(update.state.doc.toString());
    });

    view = new EditorView({
      parent: container,
      state: EditorState.create({
        doc: value,
        extensions: [basicSetup, markdown(), search({ top: true }), updateListener, decoField],
      }),
    });

    applyDecorations();
  });

  $effect(() => {
    if (view) {
      applyDecorations();
      // Sync an external value change (e.g. after opening a file).
      if (view.state.doc.toString() !== value) {
        view.dispatch({
          changes: { from: 0, to: view.state.doc.length, insert: value },
        });
      }
    }
  });
</script>

<div class="editor" bind:this={container}></div>

<style>
  .editor {
    height: 100%;
    overflow: hidden;
  }
  .editor :global(.cm-editor) {
    height: 100%;
    font-size: 14px;
  }
  .editor :global(.pill-number) {
    background: #e3f2fd;
    border-radius: 4px;
  }
  .editor :global(.pill-variable) {
    background: #e8eaf6;
    border-radius: 4px;
  }
  .editor :global(.pill-function) {
    background: #f3e8ff;
    border-radius: 4px;
  }
  .editor :global(.pill-unit) {
    background: #e8f5e9;
    border-radius: 4px;
  }
  .editor :global(.pill-cellref) {
    background: #fff3e0;
    border-radius: 4px;
  }
  .editor :global(.pill-string) {
    background: #fdf2e3;
    border-radius: 4px;
  }
  .editor :global(.cm-error) {
    text-decoration: underline wavy #e11;
    text-decoration-skip-ink: none;
  }
</style>

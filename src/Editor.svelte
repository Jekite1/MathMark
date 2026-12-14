<script lang="ts">
  import { onMount } from "svelte";
  import { EditorState } from "@codemirror/state";
  import { EditorView } from "@codemirror/view";
  import { basicSetup } from "codemirror";
  import { markdown } from "@codemirror/lang-markdown";

  interface Props {
    value?: string;
    onInput?: (v: string) => void;
  }

  let { value = "", onInput = () => {} }: Props = $props();

  let container: HTMLDivElement;

  onMount(() => {
    const updateListener = EditorView.updateListener.of((update) => {
      if (update.docChanged) {
        onInput(update.state.doc.toString());
      }
    });

    new EditorView({
      parent: container,
      state: EditorState.create({
        doc: value,
        extensions: [basicSetup, markdown(), updateListener],
      }),
    });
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
</style>

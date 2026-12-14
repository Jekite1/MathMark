<script lang="ts">
  import type { Projection } from "./types";
  import Table from "./Table.svelte";

  let {
    projection,
    onEditDefinition = () => {},
  }: {
    projection: Projection;
    onEditDefinition?: (start: number, end: number, name: string, x: number, y: number) => void;
  } = $props();
</script>

<div class="preview">
  {#if projection.diagnostics.length > 0}
    <div class="diagnostics">
      {#each projection.diagnostics as d}
        <div class="diag">⚠ {d.message}</div>
      {/each}
    </div>
  {/if}

  {#each projection.blocks as block}
    {#if block.type === "heading"}
      <svelte:element this={`h${block.level}`}>{block.text}</svelte:element>
    {:else if block.type === "paragraph"}
      <p>{block.text}</p>
    {:else if block.type === "definition"}
      <button
        type="button"
        class="def"
        title="Click to edit"
        onclick={(e) =>
          onEditDefinition(block.start, block.end, block.name, e.clientX, e.clientY)}
      >
        <code>{block.name}</code><span class="eq">=</span>{block.value}
      </button>
    {:else if block.type === "table"}
      <Table table={block.table} />
    {:else if block.type === "plot"}
      <section class="plot">{@html block.svg}</section>
    {/if}
  {/each}
</div>

<style>
  .preview {
    padding: 1rem 1.5rem;
    overflow: auto;
  }
  :global(h1) {
    font-size: 1.4rem;
    margin: 1.2rem 0 0.5rem;
  }
  :global(h2) {
    font-size: 1.1rem;
    margin: 1rem 0 0.4rem;
  }
  :global(h3) {
    font-size: 1rem;
    margin: 0.8rem 0 0.3rem;
  }
  p {
    margin: 0.4rem 0;
    color: #444;
  }
  .def {
    font-family: ui-monospace, monospace;
    margin: 0.35rem 0;
    padding: 2px 6px;
    border-radius: 4px;
    border: none;
    background: none;
    font-size: 14px;
    cursor: pointer;
  }
  .def:hover {
    background: #f0f4ff;
  }
  .def .eq {
    margin: 0 0.5rem;
    color: #999;
  }
  .diagnostics {
    border: 1px solid #f0c0c0;
    background: #fff0f0;
    border-radius: 4px;
    padding: 0.5rem 0.75rem;
    margin-bottom: 1rem;
  }
  .diag {
    color: #b00;
    font-family: ui-monospace, monospace;
    font-size: 13px;
  }
  .plot :global(svg) {
    max-width: 100%;
    height: auto;
  }
</style>

<script lang="ts">
  import type { Projection } from "./types";
  import Table from "./Table.svelte";

  let {
    projection,
    onEditDefinition = () => {},
    onEditCell = () => {},
  }: {
    projection: Projection;
    onEditDefinition?: (start: number, end: number, name: string, x: number, y: number) => void;
    onEditCell?: (start: number, end: number, label: string, x: number, y: number) => void;
  } = $props();

  // Escape HTML and turn `^(...)` / `^x` into superscripts.
  function fmt(s: string): string {
    const esc = s
      .replace(/&/g, "&amp;")
      .replace(/</g, "&lt;")
      .replace(/>/g, "&gt;");
    return esc
      .replace(/\^\(([^)]*)\)/g, "<sup>$1</sup>")
      .replace(/\^([\w.]+)/g, "<sup>$1</sup>");
  }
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
        {#if block.formula !== null}
          <div class="def-line">
            <code>{block.name}</code><span class="eq">=</span
            ><span class="f">{@html fmt(block.formula)}</span>
          </div>
          <div class="def-line sub">
            <span class="eq">=</span><span class="f">{@html fmt(block.substituted ?? "")}</span>
          </div>
          <div class="def-line res">
            <span class="eq">=</span><span class="v">{block.value}</span>
          </div>
        {:else}
          <code>{block.name}</code><span class="eq">=</span>{block.value}
        {/if}
      </button>
    {:else if block.type === "table"}
      <Table table={block.table} {onEditCell} />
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
    padding: 4px 8px;
    border-radius: 4px;
    border: none;
    background: none;
    font-size: 14px;
    cursor: pointer;
    text-align: left;
    display: block;
    width: 100%;
  }
  .def:hover {
    background: #f0f4ff;
  }
  .def .eq {
    margin: 0 0.5rem;
    color: #999;
  }
  .def-line {
    white-space: nowrap;
  }
  .def-line.sub {
    opacity: 0.55;
    padding-left: 1.6rem;
  }
  .def-line.res {
    font-weight: 600;
    padding-left: 1.6rem;
  }
  .def-line .v {
    color: #0b5e2e;
  }
  .def-line :global(sup) {
    font-size: 0.75em;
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

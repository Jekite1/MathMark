<script lang="ts">
  import type { Projection } from "./types";
  import Table from "./Table.svelte";

  let {
    projection,
    showSubstituted = true,
    onEditDefinition = () => {},
    onEditCell = () => {},
  }: {
    projection: Projection;
    showSubstituted?: boolean;
    onEditDefinition?: (start: number, end: number, name: string, x: number, y: number) => void;
    onEditCell?: (start: number, end: number, label: string, x: number, y: number) => void;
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
        {#if block.formula !== null}
          <div class="def-line">
            <span class="math def-name">{block.name}</span>
            <span class="eq">=</span>
            <span class="math">{@html block.formula}</span>
          </div>
          {#if showSubstituted}
            <div class="def-line sub">
              <span class="eq">=</span>
              <span class="math">{@html block.substituted ?? ""}</span>
            </div>
          {/if}
          <div class="def-line res">
            <span class="eq">=</span>
            <span class="math result">{@html block.value_html}</span>
          </div>
          {#if block.deps.length > 0}
            <div class="def-deps">uses {block.deps.join(", ")}</div>
          {/if}
        {:else}
          <div class="def-line">
            <span class="math def-name">{block.name}</span>
            <span class="eq">=</span>
            <span class="math result">{@html block.value_html}</span>
          </div>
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
    font-family: var(--output-font);
    font-size: var(--output-size);
  }
  :global(h1) {
    font-size: 1.55em;
    margin: 1.2rem 0 0.5rem;
  }
  :global(h2) {
    font-size: 1.2em;
    margin: 1rem 0 0.4rem;
  }
  :global(h3) {
    font-size: 1.05em;
    margin: 0.8rem 0 0.3rem;
  }
  p {
    margin: 0.4rem 0;
    color: #444;
  }
  .def {
    font-family: inherit;
    margin: 0.5rem 0;
    padding: 6px 10px;
    border-radius: 6px;
    border: 1px solid transparent;
    background: none;
    font-size: inherit;
    cursor: pointer;
    text-align: left;
    display: block;
    width: 100%;
    color: inherit;
    transition:
      background 0.12s,
      border-color 0.12s;
  }
  .def:hover {
    background: #f5f7ff;
    border-color: #dbe3fb;
  }
  .def .eq {
    margin: 0 0.55em;
    color: #9aa0aa;
    font-family: ui-monospace, monospace;
    font-size: 0.9em;
  }
  .def-line {
    display: flex;
    flex-wrap: wrap;
    align-items: baseline;
    min-height: 1.7em;
  }
  .def-name {
    font-style: italic;
  }
  .def-deps {
    font-size: 0.72em;
    color: #9aa0aa;
    font-family: ui-monospace, monospace;
    padding-left: 0.2em;
    margin-top: 1px;
  }
  .def-line.sub {
    opacity: 0.62;
  }
  .def-line.res {
    font-weight: 600;
  }
  .def-line .result :global(.m-val) {
    color: #0b5e2e;
  }
  .def-line .result :global(.m-unit) {
    color: #2f6f4f;
  }
  /* ---- Typeset math ---- */
  :global(.math) {
    font-family: var(--output-font);
    line-height: 1.45;
  }
  :global(.math .m-var),
  :global(.math .m-const) {
    font-style: italic;
  }
  :global(.math .m-fn) {
    font-style: normal;
  }
  :global(.math .m-op) {
    padding: 0 0.1em;
    color: #555;
  }
  :global(.math .m-unit) {
    font-style: normal;
  }
  :global(.math .m-val),
  :global(.math .m-num) {
    font-variant-numeric: tabular-nums;
  }
  :global(.math .m-cellref) {
    font-variant: small-caps;
    color: #9a4b00;
  }
  :global(.math sup.m-sup) {
    font-size: 0.68em;
    line-height: 0;
    vertical-align: super;
    margin-left: 0.04em;
  }
  :global(.math .m-frac) {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    vertical-align: middle;
    margin: 0 0.18em;
    line-height: 1.12;
    font-size: 0.94em;
  }
  :global(.math .m-frac-num) {
    display: block;
    padding: 0 0.3em 0.08em;
    border-bottom: 1.3px solid currentColor;
  }
  :global(.math .m-frac-den) {
    display: block;
    padding: 0.08em 0.3em 0;
  }
  :global(.math .m-sqrt) {
    display: inline-flex;
    align-items: stretch;
    vertical-align: middle;
    margin: 0 0.08em;
  }
  :global(.math .m-radical) {
    font-size: 1.22em;
    line-height: 1;
    align-self: flex-end;
    padding-right: 0.02em;
  }
  :global(.math .m-radicand) {
    display: inline-block;
    border-top: 1.3px solid currentColor;
    padding: 0.06em 0.28em 0 0.18em;
    margin-top: 0.16em;
    line-height: 1.12;
  }
  :global(.math .m-exp-frac) {
    display: inline-flex;
    flex-direction: column;
    align-items: center;
    vertical-align: middle;
    line-height: 1;
    font-size: 0.8em;
  }
  :global(.math .m-exp-bar) {
    display: block;
    width: 100%;
    min-width: 1em;
    height: 1px;
    background: currentColor;
    margin: 1px 0;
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

<script lang="ts">
  import type { Projection, HeaderGroup } from "./types";

  let { projection }: { projection: Projection } = $props();

  function headerRow(level: HeaderGroup[], ncols: number) {
    const cells: { label: string; colspan: number }[] = [];
    let col = 0;
    for (const g of level) {
      if (g.start > col) cells.push({ label: "", colspan: g.start - col });
      cells.push({ label: g.label, colspan: g.end - g.start });
      col = g.end;
    }
    if (col < ncols) cells.push({ label: "", colspan: ncols - col });
    return cells;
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

  {#if projection.definitions.length > 0}
    <section>
      <h2>Definitions</h2>
      <ul class="defs">
        {#each projection.definitions as def}
          <li><code>{def.name}</code><span class="eq">=</span>{def.value}</li>
        {/each}
      </ul>
    </section>
  {/if}

  {#each projection.tables as table}
    <section>
      <table>
        <thead>
          {#each table.header_levels as level}
            <tr>
              {#each headerRow(level, table.columns.length) as cell}
                <th colspan={cell.colspan}>{cell.label}</th>
              {/each}
            </tr>
          {/each}
          <tr>
            {#each table.columns as col}
              <th>{col.name}{col.unit ? ` [${col.unit}]` : ""}</th>
            {/each}
          </tr>
        </thead>
        <tbody>
          {#each table.rows as row}
            <tr>
              {#each row as cell}
                <td>{cell ?? ""}</td>
              {/each}
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
  {/each}

  {#each projection.plots as svg}
    <section class="plot">{@html svg}</section>
  {/each}
</div>

<style>
  .preview {
    padding: 1rem;
    overflow: auto;
  }
  h2 {
    font-size: 1rem;
    margin: 1rem 0 0.5rem;
  }
  .defs {
    list-style: none;
    padding: 0;
    font-family: ui-monospace, monospace;
  }
  .defs .eq {
    margin: 0 0.5rem;
    color: #999;
  }
  table {
    border-collapse: collapse;
    margin: 0.5rem 0 1rem;
  }
  th,
  td {
    border: 1px solid #ccc;
    padding: 4px 10px;
    text-align: right;
    font-family: ui-monospace, monospace;
    font-size: 13px;
  }
  th {
    background: #f5f5f5;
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

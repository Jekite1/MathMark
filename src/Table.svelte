<script lang="ts">
  import type { TableItem, HeaderGroup } from "./types";

  let {
    table,
    onEditCell = () => {},
  }: {
    table: TableItem;
    onEditCell?: (
      start: number,
      end: number,
      label: string,
      x: number,
      y: number,
    ) => void;
  } = $props();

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
    {#each table.rows as row, r}
      <tr>
        {#each row as cell, c}
          {@const span = table.spans[r]?.[c] ?? null}
          {@const html = table.rows_html[r]?.[c] ?? cell}
          <td>
            {#if span}
              <button
                type="button"
                class="cell formula"
                title="Click to edit formula"
                onclick={(e) =>
                  onEditCell(
                    span[0],
                    span[1],
                    `${table.columns[c]?.name ?? "cell"} · row ${r + 2}`,
                    e.clientX,
                    e.clientY,
                  )}
              >
                {@html html ?? ""}
              </button>
            {:else}
              <span class="cell">{@html html ?? ""}</span>
            {/if}
          </td>
        {/each}
      </tr>
    {/each}
  </tbody>
</table>

<style>
  table {
    border-collapse: collapse;
    margin: 0.5rem 0 1rem;
  }
  th,
  td {
    border: 1px solid #ccc;
    padding: 0;
    text-align: right;
    font-family: inherit;
    font-size: 0.94em;
    font-variant-numeric: tabular-nums;
  }
  td :global(.m-val),
  td :global(.m-num) {
    font-variant-numeric: tabular-nums;
  }
  th :global(sup),
  td :global(sup) {
    font-size: 0.7em;
    line-height: 0;
  }
  th {
    background: #f5f5f5;
    padding: 4px 10px;
  }
  td .cell {
    display: block;
    width: 100%;
    box-sizing: border-box;
    padding: 4px 10px;
    border: none;
    background: none;
    font: inherit;
    text-align: right;
    color: inherit;
  }
  td button.cell {
    cursor: pointer;
  }
  td button.cell:hover {
    background: #eef3ff;
    box-shadow: inset 0 0 0 1px #b9cdf5;
  }
</style>

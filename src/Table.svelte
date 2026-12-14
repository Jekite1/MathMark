<script lang="ts">
  import type { TableItem, HeaderGroup } from "./types";
  import { tex, varTex } from "./math";

  let {
    table,
    onEditCell = () => {},
  }: {
    table: TableItem;
    onEditCell?: (
      start: number,
      end: number,
      label: string,
      formula: boolean,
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

<div class="table-wrap">
  <table>
    <thead>
      {#each table.header_levels as level}
        <tr class="group-row">
          {#each headerRow(level, table.columns.length) as cell}
            <th class="group" colspan={cell.colspan}>{cell.label}</th>
          {/each}
        </tr>
      {/each}
      <tr class="col-row">
        {#each table.columns as col}
          <th class="col">
            <span class="col-name">{@html varTex(col.name)}</span>
            {#if col.unit_latex}
              <span class="col-unit">[ {@html tex(col.unit_latex)} ]</span>
            {/if}
          </th>
        {/each}
      </tr>
    </thead>
    <tbody>
      {#each table.rows as row, r}
        <tr>
          {#each row as cell, c}
            {@const span = table.spans[r]?.[c] ?? null}
            {@const latex = table.rows_latex[r]?.[c] ?? null}
            <td>
              {#if span}
                <button
                  type="button"
                  class="cell formula"
                  data-edit-trigger
                  title={span.formula ? "Click to edit formula" : "Click to edit value"}
                  onclick={(e) => {
                    e.stopPropagation();
                    onEditCell(
                      span.start,
                      span.end,
                      `${table.columns[c]?.name ?? "cell"} · row ${r + 2}`,
                      span.formula,
                      e.clientX,
                      e.clientY,
                    );
                  }}
                >
                  {#if latex}{@html tex(latex)}{:else}{cell ?? ""}{/if}
                </button>
              {:else}
                <span class="cell">
                  {#if latex}{@html tex(latex)}{:else}{cell ?? ""}{/if}
                </span>
              {/if}
            </td>
          {/each}
        </tr>
      {/each}
    </tbody>
  </table>
</div>

<style>
  .table-wrap {
    overflow-x: auto;
    margin: 0.75rem 0 1.25rem;
    border: 1px solid var(--border, #d8dde6);
    border-radius: 10px;
    box-shadow: 0 1px 2px rgba(15, 23, 42, 0.05);
  }
  table {
    border-collapse: collapse;
    width: 100%;
    font-family: inherit;
    font-size: 0.92em;
  }
  thead th {
    background: var(--table-head-bg, #f8fafc);
    border-bottom: 1px solid var(--border, #d8dde6);
  }
  tr.group-row th.group {
    font-size: 0.78em;
    text-transform: uppercase;
    letter-spacing: 0.05em;
    color: var(--muted, #475569);
    font-weight: 700;
    padding: 6px 12px;
    background: var(--table-group-bg, #eef2ff);
    border-bottom: 1px solid var(--border, #d8dde6);
  }
  th.col {
    padding: 7px 14px 6px;
    vertical-align: bottom;
    font-weight: 600;
    border-left: 1px solid var(--border-soft, #eef1f6);
  }
  th.col:first-child {
    border-left: none;
  }
  .col-name :global(.katex) {
    font-size: 1.02em;
    color: var(--text, #1e293b);
  }
  .col-unit {
    display: block;
    margin-top: 1px;
    font-size: 0.82em;
    color: var(--muted, #64748b);
    font-weight: 500;
    white-space: nowrap;
  }
  .col-unit :global(.katex) {
    font-size: 0.92em;
    color: var(--muted, #64748b);
  }
  tbody tr {
    border-top: 1px solid var(--border-soft, #eef1f6);
  }
  tbody tr:nth-child(even) {
    background: var(--table-zebra, #fbfcfe);
  }
  tbody tr:hover {
    background: var(--table-hover, #f4f7ff);
  }
  td {
    padding: 0;
    text-align: right;
  }
  td .cell {
    display: block;
    width: 100%;
    box-sizing: border-box;
    padding: 6px 14px;
    border: none;
    background: none;
    font: inherit;
    text-align: right;
    color: inherit;
  }
  td .cell :global(.katex) {
    font-size: 1.02em;
  }
  td button.cell {
    cursor: pointer;
  }
  td button.cell:hover {
    background: var(--table-edit-hover, #eaf1ff);
    box-shadow: inset 0 0 0 1.5px #9dbcf5;
  }
</style>

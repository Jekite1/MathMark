<script lang="ts">
  import type { TableItem, HeaderGroup } from "./types";
  import { tex, varTex } from "./math";

  let {
    table,
    onEditCell = () => {},
    onStyleChange = () => {},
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
    onStyleChange?: (layout: string, align: string) => void;
  } = $props();

  const LAYOUTS: { id: string; label: string; title: string }[] = [
    { id: "hug", label: "Hug", title: "Fit table to its content" },
    { id: "fill", label: "Fill", title: "Fill the available width" },
    { id: "fixed", label: "Fixed", title: "Fill width with equal fixed columns" },
  ];
  const ALIGNS: { id: string; title: string; icon: string }[] = [
    {
      id: "left",
      title: "Align table left",
      icon: '<svg viewBox="0 0 16 16" width="13" height="13"><path stroke="currentColor" stroke-width="1.5" d="M2 3h12M2 6.5h8M2 10h12M2 13.5h8"/></svg>',
    },
    {
      id: "center",
      title: "Align table center",
      icon: '<svg viewBox="0 0 16 16" width="13" height="13"><path stroke="currentColor" stroke-width="1.5" d="M2 3h12M4 6.5h8M2 10h12M4 13.5h8"/></svg>',
    },
    {
      id: "right",
      title: "Align table right",
      icon: '<svg viewBox="0 0 16 16" width="13" height="13"><path stroke="currentColor" stroke-width="1.5" d="M2 3h12M6 6.5h8M2 10h12M6 13.5h8"/></svg>',
    },
  ];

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

<div class="table-outer" style={`text-align:${table.align}`}>
  <div class="table-tools" role="group" aria-label="Table layout">
    {#each LAYOUTS as l}
      <button
        type="button"
        class:active={table.layout === l.id}
        title={l.title}
        onclick={(e) => {
          e.stopPropagation();
          onStyleChange(l.id, table.align);
        }}
      >
        {l.label}
      </button>
    {/each}
    <span class="tools-sep"></span>
    {#each ALIGNS as a}
      <button
        type="button"
        class="icon-btn"
        class:active={table.align === a.id}
        title={a.title}
        aria-label={a.title}
        onclick={(e) => {
          e.stopPropagation();
          onStyleChange(table.layout, a.id);
        }}
      >
        {@html a.icon}
      </button>
    {/each}
  </div>
  <div class="table-wrap layout-{table.layout}">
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
</div>

<style>
  .table-outer {
    margin: 0.75rem 0 1.25rem;
  }
  .table-tools {
    display: inline-flex;
    align-items: center;
    gap: 2px;
    margin: 0 0 5px;
    padding: 2px;
    border: 1px solid var(--border, #d8dde6);
    border-radius: 6px;
    background: var(--panel-alt, #f7f8fa);
  }
  .table-tools button {
    border: none;
    background: transparent;
    color: var(--text);
    font-size: 11px;
    padding: 2px 7px;
    border-radius: 4px;
    cursor: pointer;
    display: inline-flex;
    align-items: center;
  }
  .table-tools button:hover {
    background: var(--hover);
  }
  .table-tools button.active {
    background: var(--accent);
    color: var(--accent-fg);
    font-weight: 600;
  }
  .table-tools button.icon-btn {
    padding: 3px 5px;
  }
  .table-tools button :global(svg) {
    display: block;
  }
  .tools-sep {
    width: 1px;
    height: 14px;
    background: var(--border);
    margin: 0 2px;
  }
  .table-wrap {
    display: inline-block;
    max-width: 100%;
    overflow-x: auto;
    text-align: left;
    border: 1px solid var(--border, #d8dde6);
    border-radius: 10px;
    box-shadow: 0 1px 2px rgba(15, 23, 42, 0.05);
    vertical-align: top;
  }
  .table-wrap.layout-hug {
    width: auto;
  }
  .table-wrap.layout-fill,
  .table-wrap.layout-fixed {
    display: block;
    width: 100%;
  }
  table {
    border-collapse: collapse;
    width: auto;
    font-family: inherit;
    font-size: 0.92em;
  }
  .layout-hug table {
    width: auto;
  }
  .layout-fill table {
    width: 100%;
  }
  .layout-fixed table {
    width: 100%;
    table-layout: fixed;
  }
  .layout-fixed th,
  .layout-fixed td {
    overflow-wrap: anywhere;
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
    text-align: right;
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

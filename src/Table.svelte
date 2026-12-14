<script lang="ts">
  import type { TableItem, HeaderGroup } from "./types";

  let { table }: { table: TableItem } = $props();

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
    {#each table.rows as row}
      <tr>
        {#each row as cell}
          <td>{cell ?? ""}</td>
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
    padding: 4px 10px;
    text-align: right;
    font-family: ui-monospace, monospace;
    font-size: 13px;
  }
  th {
    background: #f5f5f5;
  }
</style>

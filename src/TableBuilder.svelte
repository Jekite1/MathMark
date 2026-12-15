<script lang="ts">
  let {
    onInsert = () => {},
    onClose = () => {},
  }: {
    onInsert?: (markdown: string) => void;
    onClose?: () => void;
  } = $props();

  let rows = $state(3);
  let cols = $state(3);
  let headers = $state([
    { name: "A", unit: "" },
    { name: "B", unit: "" },
    { name: "C", unit: "" },
  ]);
  let cells = $state<string[][]>([
    ["", "", ""],
    ["", "", ""],
    ["", "", ""],
  ]);

  function fixSize() {
    while (headers.length < cols) headers.push({ name: `C${headers.length + 1}`, unit: "" });
    if (headers.length > cols) headers.length = cols;
    cells = Array.from({ length: rows }, (_, r) =>
      Array.from({ length: cols }, (_, c) => cells[r]?.[c] ?? ""),
    );
  }

  function addRow() {
    rows += 1;
    fixSize();
  }
  function removeRow() {
    if (rows > 1) {
      rows -= 1;
      fixSize();
    }
  }
  function addCol() {
    cols += 1;
    fixSize();
  }
  function removeCol() {
    if (cols > 1) {
      cols -= 1;
      fixSize();
    }
  }

  function formatCell(raw: string): string {
    const t = raw.trim();
    if (!t) return "";
    if (t.startsWith("=")) return "`" + t.replace(/`/g, "") + "`";
    return t.replace(/\|/g, "/");
  }

  function buildMarkdown(): string {
    const head = headers
      .slice(0, cols)
      .map((h, i) => {
        const name = h.name.trim() || `C${i + 1}`;
        const unit = h.unit.trim();
        return unit ? `${name} [${unit}]` : name;
      })
      .join(" | ");
    const sep = headers
      .slice(0, cols)
      .map(() => ":---")
      .join(" | ");
    const body = cells
      .slice(0, rows)
      .map((row) => row.slice(0, cols).map(formatCell).join(" | "))
      .map((line) => `| ${line} |`)
      .join("\n");
    return `| ${head} |\n| ${sep} |\n${body}`;
  }

  function insert() {
    onInsert(`\n${buildMarkdown()}\n`);
  }
</script>

<div class="backdrop" role="presentation" onclick={onClose}>
  <div
    class="dialog"
    role="dialog"
    aria-label="Create table"
    aria-modal="true"
    tabindex="-1"
    onclick={(e) => e.stopPropagation()}
    onkeydown={() => {}}
  >
    <header class="head">
      <h2>Create table</h2>
      <button type="button" class="close" onclick={onClose}>✕</button>
    </header>
    <div class="body">
      <p class="hint">
        Fill the grid like a mini spreadsheet. Start a cell with <code>=</code> to make it a
        formula (<code>= A2 * 2</code>, <code>= mu * A2^(3/2)</code>); otherwise it is a number.
      </p>
      <div class="toolbar">
        <span>Rows</span>
        <button type="button" onclick={removeRow}>−</button>
        <span class="count">{rows}</span>
        <button type="button" onclick={addRow}>+</button>
        <span class="gap"></span>
        <span>Columns</span>
        <button type="button" onclick={removeCol}>−</button>
        <span class="count">{cols}</span>
        <button type="button" onclick={addCol}>+</button>
      </div>
      <div class="grid-wrap">
        <table class="grid">
          <thead>
            <tr>
              <th class="corner"></th>
              {#each headers.slice(0, cols) as h, c}
                <th>
                  <input class="h-name" bind:value={h.name} placeholder={`C${c + 1}`} />
                  <input class="h-unit" bind:value={h.unit} placeholder="unit (m, m^3/s…)" />
                </th>
              {/each}
            </tr>
          </thead>
          <tbody>
            {#each cells.slice(0, rows) as row, r}
              <tr>
                <th class="row-num">{r + 2}</th>
                {#each row.slice(0, cols) as _, c}
                  <td>
                    <input class="cell" bind:value={cells[r][c]} placeholder={r === 0 ? "0.5" : "= A2 * 2"} />
                  </td>
                {/each}
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <pre class="preview">{buildMarkdown()}</pre>
    </div>
    <footer class="foot">
      <button type="button" onclick={onClose}>Cancel</button>
      <button type="button" class="primary" onclick={insert}>Insert table</button>
    </footer>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    z-index: 300;
    background: rgba(15, 23, 42, 0.32);
    backdrop-filter: blur(2px);
    display: flex;
    align-items: center;
    justify-content: center;
  }
  .dialog {
    background: var(--panel, #fff);
    color: var(--text, #1a1a1a);
    border-radius: 12px;
    box-shadow: 0 24px 70px rgba(0, 0, 0, 0.28);
    width: min(720px, calc(100vw - 32px));
    max-height: calc(100vh - 64px);
    display: flex;
    flex-direction: column;
    overflow: hidden;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
    padding: 14px 18px;
    border-bottom: 1px solid var(--border, #e5e7eb);
  }
  .head h2 {
    margin: 0;
    font-size: 16px;
  }
  .close {
    border: none;
    background: none;
    cursor: pointer;
    font-size: 15px;
    color: var(--muted, #666);
    padding: 4px 6px;
    border-radius: 4px;
  }
  .close:hover {
    background: var(--hover, #f0f0f0);
  }
  .body {
    padding: 12px 18px;
    overflow: auto;
  }
  .hint {
    margin: 0 0 10px;
    font-size: 13px;
    color: var(--muted, #555);
  }
  .hint code {
    font-family: ui-monospace, monospace;
    font-size: 12px;
    background: var(--panel-alt, #f3f4f6);
    padding: 1px 4px;
    border-radius: 3px;
  }
  .toolbar {
    display: flex;
    align-items: center;
    gap: 6px;
    font-size: 12px;
    margin-bottom: 10px;
    color: var(--muted, #555);
  }
  .toolbar button {
    width: 24px;
    height: 24px;
    padding: 0;
    border: 1px solid var(--border, #ccc);
    border-radius: 5px;
    background: var(--panel, #fff);
    color: var(--text, #1a1a1a);
    cursor: pointer;
  }
  .toolbar .count {
    min-width: 16px;
    text-align: center;
    font-family: ui-monospace, monospace;
  }
  .toolbar .gap {
    width: 12px;
  }
  .grid-wrap {
    overflow: auto;
    border: 1px solid var(--border, #d8dde6);
    border-radius: 8px;
  }
  .grid {
    border-collapse: collapse;
    width: 100%;
  }
  .grid th,
  .grid td {
    border: 1px solid var(--border-soft, #e8ecf2);
    padding: 0;
  }
  .grid th.corner,
  .grid th.row-num {
    background: var(--panel-alt, #f8fafc);
    width: 30px;
    font-size: 11px;
    color: var(--muted, #888);
    text-align: center;
  }
  .grid th input {
    width: 100%;
    box-sizing: border-box;
    border: none;
    background: var(--panel-alt, #f8fafc);
    color: var(--text, #1a1a1a);
    padding: 4px 6px;
    font-size: 12px;
    outline: none;
  }
  .grid th input.h-name {
    font-weight: 600;
  }
  .grid th input.h-unit {
    color: var(--muted, #666);
    border-top: 1px solid var(--border-soft, #e8ecf2);
    font-family: ui-monospace, monospace;
    font-size: 11px;
  }
  .grid td input.cell {
    width: 100%;
    min-width: 90px;
    box-sizing: border-box;
    border: none;
    background: var(--input-bg, #fff);
    color: var(--text, #1a1a1a);
    padding: 6px 8px;
    font-size: 13px;
    font-family: ui-monospace, monospace;
    outline: none;
  }
  .grid input:focus {
    box-shadow: inset 0 0 0 2px #6b9cf5;
    background: var(--hover-soft, #f4f7ff) !important;
  }
  .preview {
    margin: 12px 0 0;
    padding: 8px 10px;
    background: var(--panel-alt, #f8fafc);
    border: 1px solid var(--border-soft, #e8ecf2);
    border-radius: 6px;
    font-family: ui-monospace, monospace;
    font-size: 11px;
    color: var(--muted, #555);
    overflow: auto;
    white-space: pre;
  }
  .foot {
    display: flex;
    justify-content: flex-end;
    gap: 8px;
    padding: 12px 18px;
    border-top: 1px solid var(--border, #e5e7eb);
    background: var(--panel-alt, #fafafa);
  }
  .foot button {
    padding: 5px 14px;
    border: 1px solid var(--border, #ccc);
    border-radius: 5px;
    background: var(--panel, #fff);
    color: var(--text, #1a1a1a);
    cursor: pointer;
    font-size: 13px;
  }
  .foot button:hover {
    background: var(--hover, #f0f0f0);
  }
  .foot .primary {
    background: var(--accent);
    border-color: var(--accent);
    color: var(--accent-fg);
  }
</style>

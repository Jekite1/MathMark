<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";
  import Editor from "./Editor.svelte";
  import Preview from "./Preview.svelte";
  import type { Projection } from "./types";

  let source = `# Weir discharge

\`b = 12.5 m\`
\`H = 2.4 m\`
\`mu = 0.385\`
\`g = 9.81 m/s^2\`

## Calculation
\`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s\`

## Table Q = f(H)

| H [m] | Q [m^3/s] |
| :--- | :--- |
| 0.5 | \`= mu * b * sqrt(2 * g) * A2^(3/2)\` |
| 1.0 | \`= mu * b * sqrt(2 * g) * A3^(3/2)\` |
| 2.4 | \`= mu * b * sqrt(2 * g) * A4^(3/2)\` |

## Plot

@plot(Q(H), H = 0..3 m)`;

  let projection: Projection = {
    definitions: [],
    tables: [],
    plots: [],
    diagnostics: [],
    pills: [],
  };

  let timer: ReturnType<typeof setTimeout> | undefined;

  async function compute() {
    projection = await invoke<Projection>("compute", { source });
  }

  function onInput(v: string) {
    source = v;
    clearTimeout(timer);
    timer = setTimeout(compute, 200);
  }

  compute();
</script>

<div class="app">
  <header class="bar">
    <span class="brand">MathMark</span>
    <span class="hint">Split view — edit on the left, live results on the right</span>
  </header>
  <div class="panes">
    <div class="pane">
      <Editor value={source} pills={projection.pills} {onInput} />
    </div>
    <div class="pane right">
      <Preview {projection} />
    </div>
  </div>
</div>

<style>
  :global(html, body, #app) {
    height: 100%;
    margin: 0;
  }
  .app {
    display: flex;
    flex-direction: column;
    height: 100vh;
    font-family: system-ui, sans-serif;
  }
  .bar {
    display: flex;
    align-items: baseline;
    gap: 1rem;
    padding: 0.5rem 1rem;
    border-bottom: 1px solid #ddd;
    background: #fafafa;
  }
  .brand {
    font-weight: 600;
  }
  .hint {
    color: #888;
    font-size: 13px;
  }
  .panes {
    flex: 1;
    display: flex;
    min-height: 0;
  }
  .pane {
    flex: 1;
    min-width: 0;
    overflow: hidden;
    border-right: 1px solid #ddd;
  }
  .pane.right {
    overflow: auto;
  }
</style>

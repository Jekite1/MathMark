<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  let source = `b = 12.5 m
H = 2.4 m
mu = 0.385
g = 9.81 m/s^2
\`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s\`

| H [m] | Q [m^3/s] |
| :--- | :--- |
| 0.5 | \`= mu * b * sqrt(2 * g) * A2^(3/2)\` |

@plot(Q(H), H = 0..3 m)`;

  let result = "";

  async function compute() {
    const projection = await invoke("compute", { source });
    result = JSON.stringify(projection, null, 2);
  }
</script>

<main>
  <h1>MathMark</h1>
  <textarea bind:value={source} rows={16} cols={70}></textarea>
  <br />
  <button onclick={compute}>Compute</button>
  <pre>{result}</pre>
</main>

<style>
  main {
    font-family: system-ui, sans-serif;
    padding: 2rem;
  }
</style>

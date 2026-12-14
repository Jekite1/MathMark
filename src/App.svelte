<script lang="ts">
  import { invoke } from "@tauri-apps/api/core";

  let source = `b = 12.5 m
H = 2.4 m
mu = 0.385
g = 9.81 m/s^2
\`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s\``;

  let result = "";

  async function evaluate() {
    result = await invoke<string>("eval_document", { source });
  }
</script>

<main>
  <h1>MathMark</h1>
  <textarea bind:value={source} rows={10} cols={60}></textarea>
  <br />
  <button onclick={evaluate}>Evaluate</button>
  <pre>{result}</pre>
</main>

<style>
  main {
    font-family: system-ui, sans-serif;
    padding: 2rem;
  }
</style>

import katex from "katex";
import "katex/dist/katex.min.css";

const cache = new Map<string, string>();

/** Render a LaTeX formula with KaTeX. Falls back to escaped text on errors. */
export function tex(source: string): string {
  return render(source, false);
}

/** Display-style rendering (full-size fractions) for standalone formulas. */
export function texDisplay(source: string): string {
  return render(source, true);
}

function render(source: string, display: boolean): string {
  if (!source) return "";
  const key = `${display ? "d:" : "i:"}${source}`;
  const hit = cache.get(key);
  if (hit !== undefined) return hit;
  let html: string;
  try {
    html = katex.renderToString(source, {
      throwOnError: false,
      strict: "ignore",
      displayMode: display,
      output: "htmlAndMathml",
    });
  } catch {
    html = `<code>${escapeHtml(source)}</code>`;
  }
  if (cache.size > 2000) cache.clear();
  cache.set(key, html);
  return html;
}

function escapeHtml(s: string): string {
  return s
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;");
}

/** Render a plain variable name as italic math. */
export function varTex(name: string): string {
  const escaped = name.replace(/([\\{}_$&#^%~])/g, "\\$1");
  return tex(`\\mathit{${escaped}}`);
}

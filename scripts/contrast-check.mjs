#!/usr/bin/env node
// Automated WCAG contrast checks for every bundled color theme.
// Verifies that text, controls, pills, editor tokens, tables and plots keep
// comfortable contrast against their backgrounds in both light and dark themes.

import { readFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { dirname, resolve } from "node:path";

const root = resolve(dirname(fileURLToPath(import.meta.url)), "..");
const source = readFileSync(resolve(root, "src/themes.ts"), "utf8");

/** Extract the theme objects from themes.ts without needing a TS runtime. */
export function parseThemes(text) {
  const themes = [];
  const themeRe = /id:\s*"([^"]+)"[\s\S]*?vars:\s*vars\(\{([\s\S]*?)\}\),\n\s*\},/g;
  let m;
  while ((m = themeRe.exec(text))) {
    const vars = {};
    const varRe = /"(--[^"]+)":\s*"([^"]+)"/g;
    let v;
    while ((v = varRe.exec(m[2]))) vars[v[1]] = v[2];
    themes.push({ id: m[1], vars });
  }
  return themes;
}

export function hexToRgb(hex) {
  const h = hex.replace("#", "").trim();
  const full =
    h.length === 3
      ? h
          .split("")
          .map((c) => c + c)
          .join("")
      : h;
  return [0, 2, 4].map((i) => parseInt(full.slice(i, i + 2), 16));
}

export function luminance(hex) {
  const [r, g, b] = hexToRgb(hex).map((c) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : Math.pow((s + 0.055) / 1.055, 2.4);
  });
  return 0.2126 * r + 0.7152 * g + 0.0722 * b;
}

export function contrast(a, b) {
  const la = luminance(a);
  const lb = luminance(b);
  const hi = Math.max(la, lb);
  const lo = Math.min(la, lb);
  return (hi + 0.05) / (lo + 0.05);
}

function resolveVar(vars, value, depth = 0) {
  if (!value) return value;
  const m = /^var\((--[^),]+)\)$/.exec(value.trim());
  if (m && vars[m[1]] && depth < 5) return resolveVar(vars, vars[m[1]], depth + 1);
  return value;
}

// [label, foreground variable, background variable, minimum ratio]
// 4.5 = WCAG AA normal text; 3.0 = large text / UI controls / graphics.
const PAIRS = [
  ["text on panel", "--text", "--panel", 4.5],
  ["text on sheet background", "--text", "--bg", 4.5],
  ["text on toolbar", "--text", "--panel-alt", 4.5],
  ["text on hover", "--text", "--hover", 4.5],
  ["text on hover-soft", "--text", "--hover-soft", 4.5],
  ["muted on panel-alt", "--muted", "--panel-alt", 4.5],
  ["muted text on panel", "--muted", "--panel", 4.5],
  ["muted text on sheet background", "--muted", "--bg", 4.5],
  ["muted text on toolbar", "--muted", "--panel-alt", 4.5],
  ["editor text", "--editor-text", "--editor-bg", 4.5],
  ["editor gutter text", "--editor-gutter-text", "--editor-gutter", 4.5],
  ["editor line numbers on active line", "--editor-gutter-text", "--editor-active", 4.5],
  ["editor number token", "--pill-number", "--editor-bg", 4.5],
  ["editor operator token", "--pill-operator", "--editor-bg", 4.5],
  ["editor punctuation token", "--pill-punct", "--editor-bg", 3.0],
  ["editor active line tokens", "--pill-number", "--editor-active", 4.5],
  ["variable pill", "--pill-variable-fg", "--pill-variable-bg", 4.5],
  ["function pill", "--pill-function-fg", "--pill-function-bg", 4.5],
  ["unit pill", "--pill-unit-fg", "--pill-unit-bg", 4.5],
  ["cell reference pill", "--pill-cellref-fg", "--pill-cellref-bg", 4.5],
  ["string pill", "--pill-string-fg", "--pill-string-bg", 4.5],
  ["result value", "--result-color", "--panel", 4.5],
  ["accent button label", "--accent-fg", "--accent", 4.5],
  ["accent text/link on panel", "--accent", "--panel", 3.0],
  ["table header text on head", "--text", "--table-head-bg", 4.5],
  ["table header text on group", "--text", "--table-group-bg", 4.5],
  ["table text on zebra", "--text", "--table-zebra", 4.5],
  ["table text on hover", "--text", "--table-hover", 4.5],
  ["table edit hover text", "--text", "--table-edit-hover", 4.5],
  ["input text", "--text", "--input-bg", 4.5],
  ["menu text", "--text", "--menu-bg", 4.5],
  ["error text on error background", "--error-text", "--error-bg", 4.5],
  ["error border vs panel", "--error-border", "--panel", 1.5],
  ["selection text", "--editor-text", "--editor-selection", 3.0],
  ["plot text", "--plot-text", "--panel", 4.5],
  ["plot axis", "--plot-axis", "--panel", 3.0],
  ["plot line", "--plot-line", "--panel", 3.0],
  ["plot dots", "--plot-dot", "--panel", 3.0],
  ["plot ticks", "--plot-tick", "--panel", 1.5],
  ["find highlight text", "--editor-text", "--find-match", 3.0],
  ["dirty path indicator", "--warning", "--panel-alt", 4.5],
];

function check(text) {
  const themes = parseThemes(text);
  if (themes.length === 0) throw new Error("No themes found in themes.ts");
  let failures = 0;
  let checks = 0;
  for (const theme of themes) {
    for (const [label, fgVar, bgVar, min] of PAIRS) {
      const fg = resolveVar(theme.vars, theme.vars[fgVar]);
      const bg = resolveVar(theme.vars, theme.vars[bgVar]);
      if (!fg || !bg) {
        console.error(`✗ ${theme.id}: missing variable for "${label}" (${fgVar} / ${bgVar})`);
        failures++;
        continue;
      }
      checks++;
      const ratio = contrast(fg, bg);
      if (ratio + 0.001 < min) {
        console.error(
          `✗ ${theme.id}: ${label} ${ratio.toFixed(2)}:1 < ${min}:1 (${fg} on ${bg})`,
        );
        failures++;
      }
    }
  }
  console.log(`${themes.length} themes, ${checks} contrast checks, ${failures} failures`);
  return failures;
}

if (process.argv[1] === fileURLToPath(import.meta.url)) {
  const src = readFileSync(resolve(root, "src/themes.ts"), "utf8");
  const failures = check(src);
  process.exit(failures ? 1 : 0);
}

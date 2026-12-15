# MathMark source format (`.calc.md`)

MathMark documents are **valid CommonMark** Markdown. Any viewer or Git host
renders them as ordinary text; MathMark additionally interprets a small set of
extensions for live calculation.

## Design principle

Plain Markdown carries the readable text. Anything Markdown cannot express
natively (computed tables, plots, generated data) goes through Markdown's own
extension mechanisms — inline code spans, fenced code blocks, and `@`-prefixed
directive lines — so the file stays portable and diff-friendly.

## Definitions

An inline code span whose content is `name = expression` is a definition:

```markdown
`b = 12.5 m`
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`
```

- `-> unit` sets the target display unit; the result is converted on evaluation.
- Definitions are evaluated in dependency order (a reactive DAG): a definition
  may reference variables defined later in the document; circular dependencies
  are reported as diagnostics.
- Built-in constant: `pi`.

## Units

Units use SI base and derived symbols (`m`, `kg`, `s`, `A`, `K`, `mol`, `cd`,
plus `N`, `Pa`, `J`, `W`, `Hz`, `L`, and prefixed forms). Compound units use
`*`, `/` and `^`: `m/s^2`, `m^3/s`.

Affine temperatures are supported as `°C` (or `degC`) and `°F` (or `degF`):
`20 °C -> K` gives `293.15 K`, `20 °C -> °F` gives `68 °F`, and differences
between temperatures are returned in kelvin.

## Tables

A Markdown table where header cells are `name [unit]` and data cells are either
a literal number or a backtick-quoted formula starting with `=`:

```markdown
| H [m] | Q [m^3/s] | v [m/s] |
| :--- | :--- | :--- |
| 0.5 | `= mu * b * sqrt(2 * g) * A2^(3/2)` | `= B2 / (b * A2)` |
```

Cell references:

- `@H` — the value of column `H` **in the current row** (row-relative).
- `A2` — the value at column `A`, spreadsheet row `2` (row 1 is the header).

A column's unit applies to its literal cells. Cells evaluate top-to-bottom,
left-to-right, so a formula may reference earlier columns in the same row and
any cell in earlier rows.

## Generated tables

A `@table` directive generates a table by sweeping an independent variable and
computing every column formula at each step — no autofill, no manual transpose:

```markdown
@table(q_h, H = 0..3 m step 0.5) {
  Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s
  v = mu * sqrt(2 * g) * H^(1/2) -> m/s
}
```

- `name` (optional) before the first `,` names the table for table-backed plots.
- `var = start..end [unit] [step step]` defines the sweep; `step` defaults to
  `(end - start) / 10`. The sweep variable is automatically the first column.
- Columns are `name = expression [-> unit]`, separated by commas or newlines.
- Columns may be nested in `group "Label" { ... }` blocks to build a multi-level
  header — no merged cells, the hierarchy is declared and rendered automatically.

## Plots

- Expression plot: `@plot(Q(H), H = 0..3 m)` samples the expression over the
  range.
- Table-backed plot: `@plot(table(q_h), x = H, y = Q)` plots two columns of a
  named `@table` (or the shorthand `@plot(table(q_h), H, Q)`).

## Exports

- `mm export file.calc.md` — self-contained HTML.
- `mm typst file.calc.md` — Typst document with tables and CeTZ plots.
- `mm latex file.calc.md` — LaTeX document with tables (`\multicolumn`
  for groups) and `pgfplots` figures.

## Presentation directives

Alignment and table layout are stored as invisible HTML comment directives
right above the block they affect, so files stay readable Markdown and work
well with Git diffs:

```markdown
<!-- @align center -->
# Centered heading

<!-- @table layout=fixed align=right -->
| H [m] | Q [m³/s] |
| :--- | :--- |
| 0.5 | 1.2 |
```

- `@align` values: `left` (default), `center`, `right`, `justify`.
- `@table layout` values: `hug` (default, shrink to content), `fill` (fill
  available width), `fixed` (fill with equal fixed columns).
- `@table align` values: `left`, `center`, `right`.

## Inline formatting

Prose supports `**bold**`, `*italic*`, `` `inline code` ``, `~~strike~~`,
`<u>underline</u>`, `<sup>sup</sup>`, `<sub>sub</sub>` and per-character font
sizes via `<span style="font-size:18px">…</span>`. The toolbar and inline text
editor wrap the current selection in these markers (bold, italic, underline,
strikethrough, code, font size, headings, lists, quotes and alignment).

## Importing documents

The open dialog and sidebar accept `.txt`, `.csv`, `.docx`, `.xlsx` and `.pdf`
files and convert them to `.calc.md`. "Import" / `File > Import into Document…`
(`⌘⇧I`) inserts the converted content into the current document instead.

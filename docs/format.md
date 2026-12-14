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
- Definitions are evaluated in document order; a definition may reference any
  earlier variable.

## Units

Units use SI base and derived symbols (`m`, `kg`, `s`, `A`, `K`, `mol`, `cd`,
plus `N`, `Pa`, `J`, `W`, `Hz`, `L`, and prefixed forms). Compound units use
`*`, `/` and `^`: `m/s^2`, `m^3/s`.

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

- `name` (optional) before the first `,` names the table (for `@plot(table=...)`).
- `var = start..end [unit] [step step]` defines the sweep; `step` defaults to
  `(end - start) / 10`.
- Columns are `name = expression [-> unit]`, separated by commas or newlines.
- Columns may be nested in `group "Label" { ... }` blocks to build a multi-level
  header — no merged cells, the hierarchy is declared and rendered automatically.

## Roadmap (structured blocks)

For constructs that outgrow plain Markdown, the format will use fenced blocks
(still valid Markdown, ignored by other renderers):

- `@plot(Q(H), H = 0..3 m)` — one-line plot directive (implemented).
- ```` ```calc ```` — a fenced block of definitions (implemented).
- ```` ```plot ```` — declarative (multi-series) plot block.
- ```` ```table ```` — multi-line generated table block.

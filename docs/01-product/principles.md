# Design principles

These principles guide what MathMark is and how it behaves. They describe the
product, not the code.

## 1. Readable and portable documents

A `.calc.md` document is valid CommonMark. Without MathMark, it still reads as
a sensible technical note. Extensions never break portability:

- Calculations are expressed through Markdown's own mechanisms — inline code
  spans, fenced code blocks and `@`-directive lines.
- Presentation hints (alignment, table layout) are invisible HTML comments, so
  other Markdown tools simply ignore them.
- The file is plain text, so it is diff-friendly, greppable and safe for
  version control.

## 2. Units are not optional

Physical quantities always carry units. The tool

- rejects arithmetic between incompatible dimensions,
- converts between compatible units automatically,
- reports a mismatch at the point where it happens, with a clear message.

A number without a unit is a plain scalar and is treated as such (for example,
a ratio or a count).

## 3. Reasoning stays visible

The reasoning is the document, not a hidden cell graph. A definition shows its
formula, its substituted values and its result side by side, so a reviewer can
follow the logic without opening a formula inspector.

## 4. Change flows automatically

The document describes *relationships*, not *snapshots*. When an input changes,
only the work that depends on it is recalculated, and every result — a value, a
table, a plot — reflects the change immediately. There is no manual refresh
step and no risk of showing stale numbers.

## 5. Predictable and honest results

- A definition can refer to values defined **later** in the document; order in
  the file does not have to mirror the dependency order.
- Circular dependencies are not silently resolved: they are reported.
- An error in one formula does not blank the whole document — the affected
  result is flagged while the rest continues to render.

## 6. One source, many outputs

The document is the single source of truth for the screen **and** for export.
Tables and plots that look right on screen export with the same data and
meaning to HTML, PDF, LaTeX, Typst and SVG.

## 7. Small, composable syntax

The format has a small core — definitions, tables, plots, directives — rather
than a large set of special constructs. Complexity is built by composing these
few building blocks (a generated table feeds a plot; a definition feeds a table
cell).

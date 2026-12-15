# DSL reference

This directory is the authoritative reference for the `.calc.md` format. It
describes every construct, its exact syntax, and what it renders.

## Format at a glance

A `.calc.md` document is valid CommonMark. MathMark interprets these
extensions:

| Construct | Syntax | Renders as |
| --- | --- | --- |
| Definition | `` `name = expression` `` | A formula block: name, formula, substituted values, result. |
| Definition fence | ```` ```calc ```` … ```` ``` ```` | A run of definitions. |
| Table | Markdown table with `name [unit]` headers | A live, unit-aware grid. |
| Generated table | `@table(...) { ... }` | A table swept over a variable. |
| Plot | `@plot(...)` | A vector chart. |
| Alignment hint | `<!-- @align … -->` | Alignment for the next block. |
| Table layout hint | `<!-- @table layout=… align=… -->` | Layout/alignment for the next table. |
| Inline formatting | `**…**`, `*…*`, `<span …>`, … | Rich text in prose. |

## What renders a formula

Only these constructs produce **typeset math** (a rendered formula):

1. A **definition** inline code span — the formula itself.
2. A **formula cell** in a table — a backtick span starting with `=`.
3. A **generated table column** formula.
4. An **expression plot** `@plot(f(x), …)` — the plotted function.

Everything else — headings, paragraphs, lists, links, inline code that is not a
definition — renders as ordinary text.

## Sections

- [Document structure](document.md) — headings, paragraphs, comments, fences.
- [Definitions](definitions.md) — the `name = expression` form.
- [Expressions](expressions.md) — numbers, operators, functions, precedence.
- [Units](units.md) — unit syntax.
- [Tables](tables.md) — explicit tables and cell references.
- [Generated tables](generated-tables.md) — the `@table` directive.
- [Plots](plots.md) — the `@plot` directive.
- [Directives](directives.md) — alignment and table-layout hints.
- [Text formatting](text-formatting.md) — inline rich text.
- [Examples](examples.md) — complete documents.

## Notation used here

- `<name>`, `<expression>`, `<unit>` are placeholders.
- `[ … ]` marks an optional part.
- `a | b` means "a or b".
- `…` means "and so on".

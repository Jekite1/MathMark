# Directives and presentation hints

Directives are `@`-prefixed lines that produce computed content (`@table`,
`@plot`). Presentation hints are HTML comments that set how the next block is
shown. Both keep the file valid Markdown.

## Alignment hint

An alignment hint applies to the **next** heading or paragraph:

```markdown
<!-- @align <value> -->
```

| Value | Meaning |
| --- | --- |
| `left` | Left-aligned (default). |
| `center` | Centre-aligned. |
| `right` | Right-aligned. |
| `justify` | Justified. |

### Example

```markdown
<!-- @align center -->
# Centered heading
```

## Table layout hint

A table hint applies to the **next** table:

```markdown
<!-- @table layout=<layout> align=<align> -->
```

| Key | Values |
| --- | --- |
| `layout` | `hug` (default, fit content), `fill` (fill width), `fixed` (equal fixed columns) |
| `align` | `left` (default), `center`, `right` |

### Example

```markdown
<!-- @table layout=fixed align=right -->
| H [m] | Q [m^3/s] |
| :--- | :--- |
| 0.5 | 1.2 |
```

## Why hints are comments

Hints are written as HTML comments so other Markdown viewers and Git hosts
ignore them. The document remains portable; only MathMark acts on the hint.

## Effect on the rendered sheet

- Alignment moves the text or table within the page.
- Table layout changes whether the table hugs its content or stretches to fill
  the available width (with fixed mode giving equal columns).

These settings can also be changed with the toolbar (for text) and the small
bar above each table (for tables), which write or update the hint comment for
you.

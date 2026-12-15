# Tables (explicit)

## Syntax

A Markdown table whose header cells are `name [unit]` and whose data cells are
literals or formulas:

```markdown
| <name> [<unit>] | <name> [<unit>] | …
| :--- | :--- | … |
| <literal or =formula> | … |
```

### Rules

- Row 1 is the header: each cell is a column name with an optional unit in
  square brackets.
- Row 2 is the separator (dashes, optional `:` for column text alignment).
- Each further row is a data row.
- A data cell is a **literal number** (assigned the column unit) or a **formula**
  written as a backtick span starting with `=`.

## Example

```markdown
| H [m] | Q [m^3/s] | v [m/s] |
| :--- | :--- | :--- |
| 0.5 | `= mu * b * sqrt(2 * g) * A2^(3/2)` | `= B2 / (b * A2)` |
| 1.0 | `= mu * b * sqrt(2 * g) * A3^(3/2)` | `= B3 / (b * A3)` |
```

## Cell references

Two reference forms are available inside a formula cell:

| Reference | Meaning |
| --- | --- |
| `@<col>` | The value of column `<col>` **in the current row**. |
| `<col><row>` | The value at column `<col>`, row `<row>` (row `1` is the header). |

Example: `@H` is the `H` value on the same row; `A2` is column `A`, data row 2.

## Evaluation order

Cells evaluate top-to-bottom and left-to-right. A formula may reference:

- any cell in an earlier row;
- an earlier column in its own row.

A reference to a not-yet-computed cell (a later column in the same row, or a
later row) is not available.

## Units

A column's unit applies to its literal cells. Formula cells must produce a
result compatible with the column unit; otherwise a diagnostic is shown.

## Rendering

The table renders as a grid with the header units shown beneath each column
name. Formula cells show their computed value and can be clicked to edit.

## Layout and alignment

Control width and placement with a comment directly above the table — see
[Directives](directives.md).

# Tables

MathMark tables are Markdown tables with typed columns. There are two kinds:

- **Explicit tables** — written by hand.
- **Generated tables** — produced by sweeping an independent variable.

## Explicit tables

A header row names each column, optionally with a unit in square brackets. A
separator row follows, then data rows:

```markdown
| H [m] | Q [m^3/s] | v [m/s] |
| :--- | :--- | :--- |
| 0.5 | `= mu * b * sqrt(2 * g) * A2^(3/2)` | `= B2 / (b * A2)` |
| 1.0 | `= mu * b * sqrt(2 * g) * A3^(3/2)` | `= B3 / (b * A3)` |
```

- Header cell `H [m]` declares column `H` with unit metre.
- A data cell is either a **literal number** (which takes the column unit) or a
  **formula** written as a backtick span starting with `=`.

### Cell references

- `@H` — the value of column `H` **in the current row**.
- `A2` — the value at column `A`, row `2`, where row `1` is the header row.

Cells evaluate top-to-bottom and left-to-right, so a formula can refer to
earlier columns in its own row and to any cell in earlier rows.

### Example

In the table above, the formula in the `Q` column uses `A2` to read the `H`
value on its own row, and the `v` formula uses `B2` (the `Q` cell just
computed) and `A2`.

## Generated tables

A generated table sweeps an independent variable and computes each column
formula at every step. See
[Generated tables](../04-dsl-reference/generated-tables.md) for the syntax, and
[Parameter sweep](../06-workflows/parameter-sweep.md) for a full example.

## Layout and alignment

Every table can control its width behaviour and its horizontal placement. See
[Table layout](../03-user-guide/formatting.md#table-layout-and-alignment).

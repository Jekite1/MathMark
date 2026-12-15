# Generated tables (`@table`)

## Syntax

A `@table` directive sweeps an independent variable over a range and computes
column formulas at every step.

```markdown
@table([<name>,] <var> = <start>..<end> [<unit>] [step <step>]) {
  <col> = <expression> [-> <unit>]
  <col> = <expression> [-> <unit>]
  …
}
```

### Parts

- `<name>` — optional table name, used to refer to this table from a
  [table-backed plot](plots.md).
- `<var>` — the independent (sweep) variable.
- `<start>..<end>` — the range.
- `<unit>` — the unit applied to the range (after the range).
- `step <step>` — the step size. If omitted, it defaults to
  `(end − start) / 10`.
- `{ … }` — the column formulas, separated by commas or newlines.

## Example

```markdown
@table(q_h, H = 0..3 m step 0.5) {
  Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s
  v = mu * sqrt(2 * g) * H^(1/2) -> m/s
}
```

This sweeps `H` from `0` to `3 m` in steps of `0.5 m` and computes `Q` and `v`
at each step. The sweep variable `H` is automatically the first column.

## Grouped (multi-level) headers

Wrap columns in `group "Label" { … }` blocks to build a multi-level header:

```markdown
@table(q_h, H = 0..3 m step 1) {
  group "Hydraulics" {
    Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s
    v = mu * sqrt(2 * g) * H^(1/2) -> m/s
  }
  group "Geometry" {
    A = b * H -> m^2
  }
}
```

The groups render as an upper header row spanning their columns; the individual
columns render beneath.

## Target units

Each column formula may end with `-> unit` to convert its result for display,
just like a definition.

## Rendering

The generated table renders like an explicit table, with:

- the sweep variable as the first column;
- group headers when present;
- unit labels under each column name;
- computed values for every step.

## Using a generated table in a plot

Give the table a name and reference it from `@plot`:

```markdown
@plot(table(q_h), x = H, y = Q)
```

See [Plots](plots.md).

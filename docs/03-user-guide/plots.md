# Plots

A plot is declared with an `@plot` directive and renders as a vector chart.

## Expression plots

Plot a single expression over a range of an independent variable:

```markdown
@plot(Q(H), H = 0..3 m)
```

- `Q(H)` is the expression to plot, written as a function of `H`.
- `H = 0..3 m` is the range, with the unit applied to both ends.

The plot samples the expression across the range and draws the curve. The axis
labels reflect the units of the independent variable and of the result.

## Table-backed plots

Plot two columns of a **named** generated table:

```markdown
@plot(table(q_h), x = H, y = Q)
```

- `table(q_h)` selects the generated table named `q_h` (see
  [Generated tables](../04-dsl-reference/generated-tables.md)).
- `x = H` and `y = Q` name the columns to plot.

A shorthand lets you omit the `x =` / `y =` labels:

```markdown
@plot(table(q_h), H, Q)
```

## What you see

- A line through the sampled points.
- Point markers when the series has a small number of points (so individual
  samples remain readable).
- Axis labels including units.

## Exporting plots

Plots are vector graphics, so they stay sharp when the document is exported to
HTML, PDF, LaTeX, Typst or SVG (see [Export](export.md)).

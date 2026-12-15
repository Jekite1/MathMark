# Plots (`@plot`)

## Expression plot

Plot an expression over a range of an independent variable:

```markdown
@plot(<expr>(<var>), <var> = <start>..<end> [<unit>])
```

### Example

```markdown
@plot(Q(H), H = 0..3 m)
```

- `<expr>(<var>)` is the expression to plot, written as a function of the
  variable.
- The range `<start>..<end>` sets the sampling interval; a trailing unit
  applies to both ends.

## Table-backed plot

Plot two columns of a named generated table:

```markdown
@plot(table(<name>), x = <col>, y = <col>)
```

### Example

```markdown
@plot(table(q_h), x = H, y = Q)
```

`table(q_h)` selects the generated table named `q_h`; `x = H` and `y = Q` name
the columns.

### Shorthand

The `x =` / `y =` labels can be omitted; columns are then given in `x, y` order:

```markdown
@plot(table(q_h), H, Q)
```

## Rendering

- The expression or column data is sampled across the range.
- A line connects the points.
- Point markers appear when there are few points (so individual samples stay
  readable).
- Axis labels include the units of the data.

## Notes

- The expression in an expression plot must be a function of the declared
  variable, using definitions from the document.
- A table-backed plot requires the referenced `@table` to have a name.

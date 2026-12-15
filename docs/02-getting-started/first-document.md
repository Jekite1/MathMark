# Your first document

This guide walks through a complete calculation from scratch. By the end you
will have a document with inputs, a formula, a table and a plot.

## 1. Create a new document

Open MathMark. A new untitled document is shown. Save it early — for example
`weir.calc.md` — so it has a `.calc.md` extension.

## 2. Write a heading and your inputs

Type a heading and then define your inputs as inline code spans. Each input is
a name, an equals sign and a value with a unit:

```markdown
# Broad-crested weir discharge capacity

## Inputs

`b = 12.5 m`
`H = 2.4 m`
`mu = 0.385`
`g = 9.81 m/s^2`
```

The definitions render as formula blocks: the name, the formula and the value.
`mu` has no unit — it is a dimensionless coefficient.

## 3. Add a formula that uses them

```markdown
## Calculation

`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`
```

The `-> m^3/s` asks for the result in cubic metres per second. MathMark shows
the formula, the substituted values and the computed result.

## 4. Add a table

```markdown
## Discharge curve

| H [m] | Q [m^3/s] |
| :--- | :--- |
| 0.5 | `= mu * b * sqrt(2 * g) * A2^(3/2)` |
| 1.0 | `= mu * b * sqrt(2 * g) * A3^(3/2)` |
| 2.4 | `= mu * b * sqrt(2 * g) * A4^(3/2)` |
```

Each formula cell references the `H` value on its own row with `A2`, `A3`, `A4`
(`A` is the first column, and row `1` is the header). See
[Tables](../03-user-guide/tables.md).

## 5. Add a plot

```markdown
## Plot

@plot(Q(H), H = 0..3 m)
```

This samples `Q` as `H` runs from `0` to `3 m` and draws the curve.

## 6. Review and export

Switch between the **Source**, **Split** and **Sheet** views to see the raw text
and the rendered result. When you are happy, export the document (see
[Export](../03-user-guide/export.md)).

## Next steps

- Learn the full syntax in the [DSL reference](../04-dsl-reference/).
- See worked examples in [Workflows](../06-workflows/).

# Workflow: weir discharge calculation

A complete, reusable engineering calculation.

## Goal

Compute the discharge capacity of a broad-crested weir for a range of water
heads, and produce a report-ready curve.

## Steps

1. **State the problem and inputs.** Write a heading and one definition per
   input, each with its unit:

   ```markdown
   # Broad-crested weir discharge capacity

   `b = 12.5 m`
   `H = 2.4 m`
   `mu = 0.385`
   `g = 9.81 m/s^2`
   ```

2. **Derive the formula.** Add the discharge formula, requesting `m^3/s`:

   ```markdown
   `Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`
   ```

   The sheet shows the substituted values and the result.

3. **Tabulate the curve.** Add a table that evaluates `Q` (and, if needed, the
   velocity `v`) for several heads, using `A2`, `A3`, … to reference the `H`
   value on each row:

   ```markdown
   | H [m] | Q [m^3/s] | v [m/s] |
   | :--- | :--- | :--- |
   | 0.5 | `= mu * b * sqrt(2 * g) * A2^(3/2)` | `= B2 / (b * A2)` |
   | 1.0 | `= mu * b * sqrt(2 * g) * A3^(3/2)` | `= B3 / (b * A3)` |
   | 2.4 | `= mu * b * sqrt(2 * g) * A4^(3/2)` | `= B4 / (b * A4)` |
   ```

4. **Plot the curve.** Add an expression plot over the operating range:

   ```markdown
   @plot(Q(H), H = 0..3 m)
   ```

5. **Review.** Switch to **Sheet** and confirm every value, table and plot.
   Fix any diagnostics.

6. **Export.** Export to PDF (or HTML/LaTeX/Typst) for the report.

## Variations

- Use a [generated table](parameter-sweep.md) instead of the explicit table to
  sweep a finer or wider range without writing every row by hand.
- Change `b`, `H` or `mu` and watch the formula, table and plot update together.

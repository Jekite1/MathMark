# Workflow: parameter sweep with a generated table

Use a generated table when you want many rows of a computation over a range,
without writing each row by hand.

## Goal

Produce a table of discharge and velocity across a range of heads, then plot
one of the columns.

## Steps

1. **Define inputs.**

   ```markdown
   `mu = 0.385`
   `b = 12.5 m`
   `g = 9.81 m/s^2`
   ```

2. **Declare the sweep.** Name the table `q_h` and sweep `H` from `0` to `3 m`
   in `0.5 m` steps, computing `Q` and `v`:

   ```markdown
   @table(q_h, H = 0..3 m step 0.5) {
     Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s
     v = mu * sqrt(2 * g) * H^(1/2) -> m/s
   }
   ```

   The sheet shows a table with `H` as the first column, followed by `Q` and
   `v`.

3. **Group columns (optional).** Wrap related columns in `group "…" { … }`
   blocks to build a multi-level header:

   ```markdown
   @table(q_h, H = 0..3 m step 0.5) {
     group "Hydraulics" {
       Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s
       v = mu * sqrt(2 * g) * H^(1/2) -> m/s
     }
     group "Geometry" {
       A = b * H -> m^2
     }
   }
   ```

4. **Plot a column.** Reference the named table:

   ```markdown
   @plot(table(q_h), x = H, y = Q)
   ```

5. **Adjust the sweep.** Change the range or the `step` value and the table and
   plot update together.

## Tips

- The step defaults to one-tenth of the range when omitted.
- Keep the table name short and descriptive; it is only used to reference the
  table from a plot.

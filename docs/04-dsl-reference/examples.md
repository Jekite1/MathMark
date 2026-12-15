# DSL examples

Complete documents illustrating the format.

## Example 1 — Weir discharge

```markdown
# Broad-crested weir discharge capacity

## Input data

`b = 12.5 m`
`H = 2.4 m`
`mu = 0.385`
`g = 9.81 m/s^2`

## Hydraulic calculation

The discharge is:
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`

## Discharge curve

| H [m] | Q [m^3/s] | v [m/s] |
| :--- | :--- | :--- |
| 0.5 | `= mu * b * sqrt(2 * g) * A2^(3/2)` | `= B2 / (b * A2)` |
| 1.0 | `= mu * b * sqrt(2 * g) * A3^(3/2)` | `= B3 / (b * A3)` |

## Plot

@plot(Q(H), H = 0..3 m)
```

## Example 2 — Generated table with grouped headers

```markdown
# Discharge and velocity across head H

`mu = 0.385`
`b = 12.5 m`
`g = 9.81 m/s^2`

@table(q_h, H = 0..3 m step 0.5) {
  group "Hydraulics" {
    Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s
    v = mu * sqrt(2 * g) * H^(1/2) -> m/s
  }
  group "Geometry" {
    A = b * H -> m^2
  }
}

@plot(table(q_h), x = H, y = Q)
```

## Example 3 — Affine temperatures

```markdown
# Affine temperature units

`t_cold = 20 °C`
`t_hot = 36.6 °C`
`t_kelvin = t_hot -> K`
`t_fahrenheit = t_hot -> °F`
`delta = t_hot - t_cold`
```

`t_kelvin` shows about `309.75 K`, `t_fahrenheit` about `97.88 °F`, and
`delta` is a temperature difference expressed in kelvin.

## Example 4 — Alignment and table layout

```markdown
<!-- @align center -->
# Results

<!-- @table layout=fixed align=center -->
| H [m] | Q [m^3/s] |
| :--- | :--- |
| 0.5 | 1.2 |
| 1.0 | 3.4 |
```

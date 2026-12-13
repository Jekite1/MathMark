# Broad-crested weir discharge capacity

## 1. Input data

Weir crest width:
`b = 12.5 m`

Head over the crest:
`H = 2.4 m`

Discharge coefficient:
`mu = 0.385`

Gravitational acceleration:
`g = 9.81 m/s^2`

## 2. Hydraulic calculation

The discharge through the weir is given by:
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`

## 3. Discharge curve table Q = f(H)

| Head H [m] | Discharge Q [m^3/s] | Velocity v [m/s] |
| :--- | :--- | :--- |
| 0.5 | `= mu * b * sqrt(2 * g) * A2^(3/2)` | `= B2 / (b * A2)` |
| 1.0 | `= mu * b * sqrt(2 * g) * A3^(3/2)` | `= B3 / (b * A3)` |
| 2.4 | `= mu * b * sqrt(2 * g) * A4^(3/2)` | `= B4 / (b * A4)` |

## 4. Discharge curve

@plot(Q(H), H = 0..3 m)

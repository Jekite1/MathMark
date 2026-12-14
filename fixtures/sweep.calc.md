# Discharge and velocity across head H

## Input

`mu = 0.385`
`b = 12.5 m`
`g = 9.81 m/s^2`

## Generated table (parameter sweep)

@table(q_h, H = 0..3 m step 0.5) {
  Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s
  v = mu * sqrt(2 * g) * H^(1/2) -> m/s
}

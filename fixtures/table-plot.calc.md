# Broad-crested weir: table-backed plot

`g = 9.81 m/s^2`
`b = 12.5 m`
`mu = 0.385`

## Sweep table

@table(q_h, H = 0..3 m step 0.5) {
  group "Hydraulics" {
    Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s
    v = mu * sqrt(2 * g) * H^(1/2) -> m/s
  }
}

## Plot from the table columns

@plot(table(q_h), x = H, y = Q)

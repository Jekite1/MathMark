# Grouped columns (multi-level header)

`mu = 0.385`
`b = 12.5 m`
`g = 9.81 m/s^2`

@table(q_h, H = 0..3 m step 1) {
  group "Hydraulics" {
    Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s
    v = mu * sqrt(2 * g) * H^(1/2) -> m/s
  }
  group "Geometry" {
    A = b * H -> m^2
  }
}

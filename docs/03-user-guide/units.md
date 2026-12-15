# Units

MathMark treats physical units as part of every value, so conversions are
automatic and mistakes are caught early.

## Writing units

Write a unit directly after a number (no space is required, but a space reads
better):

```markdown
`b = 12.5 m`
`g = 9.81 m/s^2`
```

Compound units use `*` for multiplication, `/` for division and `^` for powers:

- `m/s^2` — metres per second squared.
- `m^3/s` — cubic metres per second.
- `kg * m / s^2` — equivalent to a newton.

## Automatic conversion

Assign a target unit with `->` and the result is converted for display:

```markdown
`t = 20 °C -> K`
```

## Dimension checking

Every quantity has a dimension. Adding or comparing quantities with different
dimensions is an error, reported as a diagnostic. For example, adding a length
to a pressure is rejected rather than producing a meaningless number.

## Affine temperatures

Celsius and Fahrenheit are *affine* units: their zero is not physical zero, so
conversion uses both a scale and an offset.

```markdown
`t_cold = 20 °C`
`t_hot = 36.6 °C`
`t_kelvin = t_hot -> K`        # ≈ 309.75 K
`t_fahrenheit = t_hot -> °F`   # ≈ 97.88 °F
`delta = t_hot - t_cold`       # a difference, expressed in kelvin
```

Key behaviours:

- `20 °C -> K` gives `293.15 K`.
- `20 °C -> °F` gives `68 °F`.
- The **difference** between two temperatures is a temperature interval and is
  expressed in kelvin (the natural unit for differences), not in degrees.

## Scalars

A number with no unit is a scalar (dimensionless). Scalars are used for
coefficients, counts and the arguments of functions such as `sin` or `exp`.
Functions like `sin` require a scalar argument and reject a unit-carrying one.

## Full unit list

See the [units catalog](../05-reference/units-catalog.md) for every supported
unit and prefix.

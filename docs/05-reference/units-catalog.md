# Units catalog

## SI base units

| Symbol | Dimension |
| --- | --- |
| `m` | length |
| `kg` | mass |
| `s` | time |
| `A` | electric current |
| `K` | temperature |
| `mol` | amount of substance |
| `cd` | luminous intensity |

## Length, mass, time

| Symbol | Meaning |
| --- | --- |
| `km` | kilometre |
| `cm` | centimetre |
| `mm` | millimetre |
| `g` | gram |
| `t` | tonne (metric) |
| `min` | minute |
| `h` | hour |

## Volume and mechanics

| Symbol | Meaning |
| --- | --- |
| `L` | litre |
| `N` | newton (force) |
| `Pa` | pascal (pressure) |
| `kPa` | kilopascal |
| `MPa` | megapascal |
| `GPa` | gigapascal |

## Energy and power

| Symbol | Meaning |
| --- | --- |
| `J` | joule (energy) |
| `kJ` | kilojoule |
| `MJ` | megajoule |
| `W` | watt (power) |
| `kW` | kilowatt |
| `MW` | megawatt |

## Frequency and electricity

| Symbol | Meaning |
| --- | --- |
| `Hz` | hertz (frequency) |
| `V` | volt (voltage) |
| `Ohm` | ohm (resistance) |

## Temperature

| Symbol | Also written | Meaning |
| --- | --- | --- |
| `K` | — | kelvin |
| `°C` | `degC` | degrees Celsius (affine) |
| `°F` | `degF` | degrees Fahrenheit (affine) |

## Compound units

Any of the above can be combined with `*`, `/` and `^`:

```markdown
m/s^2
m^3/s
kg*m/s^2
W/m^2
```

## Display units

When a result is displayed, MathMark picks the most natural named unit for its
dimension (for example, pressure is shown in `Pa`, `kPa`, `MPa` or `GPa` as
appropriate). Use a `-> unit` target to force a specific unit.

## Notes

- Unit symbols are case-sensitive: `A` is ampere, not the prefix atto-; `Hz` is
  hertz.
- `Ohm` is capitalised; the ohm symbol `Ω` is not used in the source.
- Temperatures written in `°C` or `°F` are affine; see
  [Units guide](../03-user-guide/units.md).

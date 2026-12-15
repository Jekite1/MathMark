# Function reference

## Calling conventions

```markdown
sqrt(2 * g)      # one argument, parentheses
sin(x)           # one argument
```

A function of one argument may omit the parentheses and apply directly:

```markdown
sin P            # sin(P)
```

## Functions

| Function | Arguments | Result |
| --- | --- | --- |
| `sqrt(x)` | 1 | Square root. The result carries `x`'s unit to the power ½. |
| `abs(x)` | 1 | Absolute value (unit preserved). |
| `sin(x)` | 1 | Sine (scalar argument). |
| `cos(x)` | 1 | Cosine (scalar argument). |
| `tan(x)` | 1 | Tangent (scalar argument). |
| `exp(x)` | 1 | Exponential eˣ (scalar argument). |
| `ln(x)` | 1 | Natural logarithm (scalar argument). |
| `log(x)` | 1 | Base-10 logarithm (scalar argument). |

## Notes

- `sin`, `cos`, `tan`, `exp`, `ln` and `log` require a **scalar** (dimensionless)
  argument. Passing a quantity with a unit is a diagnostic.
- `sqrt` accepts a quantity with a unit; the unit is raised to the power ½ (for
  example `sqrt(m^2)` is `m`).
- `abs` preserves the unit.
- The constant `pi` is always available and needs no definition.

## No other built-ins

Anything else is treated as a variable or, in a cell formula, a cell reference.
An undefined name is reported as a diagnostic.

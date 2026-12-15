# Units (DSL syntax)

## Writing a unit

A unit follows a number directly (an optional space is allowed):

```markdown
12.5 m
20 °C
```

## Compound units

Combine units with `*`, `/` and `^`:

```markdown
m/s^2        # metres per second squared
m^3/s        # cubic metres per second
kg*m/s^2     # kilogram-metre per second squared (a newton)
```

Use parentheses only where necessary for readability; the syntax follows the
expression precedence (power binds tighter than `*` and `/`).

## Affine temperature units

| Written | Meaning |
| --- | --- |
| `°C` or `degC` | degrees Celsius |
| `°F` or `degF` | degrees Fahrenheit |

Affine units have an offset, so `0 °C` is not physical zero. See
[Units guide](../03-user-guide/units.md) for conversion behaviour.

## Target units

A definition or table column can declare a target unit after `->`:

```markdown
`t = t_hot -> K`
```

The result is converted into the target unit for display. The target unit must
be dimensionally compatible.

## Where units appear

- After a number in a definition: `b = 12.5 m`.
- In a table header cell: `| H [m] |`.
- In a generated-table range: `H = 0..3 m`.
- In a plot range: `H = 0..3 m`.
- After `->` as a target unit.

## Full list

See the [units catalog](../05-reference/units-catalog.md).

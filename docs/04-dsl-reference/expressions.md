# Expressions

An expression is a formula built from numbers, units, variables, cell
references, function calls and operators.

## Numbers

```markdown
12.5
0.385
2
```

A number is an optional sign, digits, an optional decimal point and digits.
Scientific notation is also accepted: `1.5e3`.

## Quantities (numbers with units)

A number immediately followed by a unit is a quantity:

```markdown
12.5 m
9.81 m/s^2
293.15 K
```

## Variables

A variable is a name defined elsewhere by a definition:

```markdown
mu * b
```

## Cell references

Inside a table formula, a cell reference reads a table cell:

```markdown
A2          # column A, row 2
@H          # column H, current row
```

See [Tables](tables.md).

## Operators

| Operator | Meaning |
| --- | --- |
| `+` `-` | addition, subtraction |
| `*` | multiplication |
| `/` | division |
| `^` | power |
| `-` (prefix) | negation |

See [Operators](../05-reference/operators.md) for precedence and associativity.

## Function calls

```markdown
sqrt(2 * g)
sin(x)
exp(x)
```

Arguments are comma-separated expressions. See
[Functions](../05-reference/functions.md).

A function of one argument may omit the parentheses, with the argument applied
directly:

```markdown
sin P      # same as sin(P)
```

## Parentheses

Parentheses group sub-expressions and control precedence:

```markdown
H^(3/2)
(a + b) / c
```

## Precedence

Evaluation follows the standard order (see
[Operators](../05-reference/operators.md)): parentheses first, then powers,
then multiplication and division, then addition and subtraction.

## Units inside expressions

Units are part of the quantity they follow. Powers of quantities with units
apply to the unit too, so `H^(3/2)` with `H = 2.4 m` yields a quantity in
`m^(3/2)`, which then combines with the other factors to produce `m^3/s`.

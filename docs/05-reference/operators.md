# Operators and precedence

## Operators

| Operator | Meaning | Associativity |
| --- | --- | --- |
| `^` | power | right-to-left |
| `-` (prefix) | negation | — |
| `*` | multiplication | left-to-right |
| `/` | division | left-to-right |
| `+` | addition | left-to-right |
| `-` | subtraction | left-to-right |

## Precedence (highest first)

1. Parentheses `( … )`
2. Function calls `sqrt(…)`, `sin(…)`, …
3. Power `^`
4. Prefix negation `-`
5. Multiplication `*` and division `/`
6. Addition `+` and subtraction `-`

## Examples

| Expression | Interpreted as |
| --- | --- |
| `a * b + c` | `(a * b) + c` |
| `a + b / c` | `a + (b / c)` |
| `H^(3/2)` | `H ^ (3/2)` |
| `2 * g` | `2 * g` |
| `-x^2` | `-(x^2)` |

Use parentheses whenever the intended grouping is not obvious — the formula is
read by people, not only by the tool.

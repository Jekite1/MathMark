# Diagnostics

A diagnostic is a message MathMark shows when something in the document cannot
be evaluated. Diagnostics appear at the top of the sheet and near the affected
content.

## Behaviour

- A diagnostic is **local**: the affected result is omitted, but the rest of
  the document still renders.
- Diagnostics update live as you edit.

## Common diagnostics

| Message | Meaning |
| --- | --- |
| Unknown function | A called function is not defined (see [Functions](functions.md)). |
| Unknown name / variable | A name is used but never defined. |
| Dimension mismatch | An operation or target unit is incompatible with a value's dimension. |
| Circular dependency | A group of definitions depends on itself in a loop. |
| Non-scalar argument | A function that needs a scalar (like `sin`) got a unit-carrying value. |
| Wrong arity | A function was given the wrong number of arguments. |
| Invalid syntax | The document has a malformed definition, table, plot or directive. |
| Unterminated unit | A table header's `[unit]` bracket is not closed. |

## Fixing a diagnostic

1. Read the message — it names the offending construct and often the value
   involved.
2. Check the source at the reported location (clicking or the find bar can
   help locate it).
3. Correct the syntax or the units, then confirm the diagnostic clears.

## Dimension mismatches, in particular

The most common diagnostic is a dimension mismatch. It means the units do not
work out, for example:

- adding a length to a pressure;
- converting a mass to `m^3/s`;
- giving a formula cell a result whose unit differs from its column unit.

Check that both sides of the expression (and the target unit, if any) express
the same physical dimension.

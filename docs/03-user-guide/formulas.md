# Formulas and definitions

## Writing a definition

A definition assigns a name to an expression. It is written as an inline code
span:

```markdown
`b = 12.5 m`
`H = 2.4 m`
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`
```

Each definition renders as a formula block showing, in order:

1. the **name**;
2. the **formula**;
3. the **substituted** values (each variable replaced by its number);
4. the **result**, in the target unit if one was given.

The `-> unit` part is optional. Without it, the result is shown in its natural
units.

## What counts as a definition

Only an inline code span whose content is `name = expression` is treated as a
definition. A backtick span that is not a definition (for example a filename or
a literal `*emphasis*`) renders as ordinary inline code.

## Forward references

A definition can use a value defined *later* in the document:

```markdown
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`

`b = 12.5 m`
`H = 2.4 m`
```

The order in the file does not matter; dependencies are resolved automatically.

## The built-in constant

`pi` is always available:

```markdown
`area = pi * r^2 -> m^2`
```

## Functions

Functions are called with parentheses: `sqrt(2 * g)`, `sin(x)`, `exp(x)`.
A few functions also accept the application form without parentheses for a
single argument, for example `sin P` is `sin(P)`.

See the full list in [Functions](../05-reference/functions.md).

## Operators and precedence

The usual arithmetic operators are available. See
[Operators](../05-reference/operators.md) for the complete precedence table.

## Variable names

A name is a sequence of letters and digits, optionally ending in digits for
numbered variables (`H1`, `H2`). Names are case-sensitive: `q` and `Q` are
different variables.

## Reuse and substitution

Because definitions are named, reuse the same quantity throughout the document
without repeating the formula. When you change an input, every formula that
uses it — directly or indirectly — updates automatically.

## Errors

If a formula has a problem — an unknown function, a dimension mismatch, a
circular reference — a diagnostic is shown and the result is omitted, but the
rest of the document still renders. See
[Diagnostics](../05-reference/diagnostics.md).

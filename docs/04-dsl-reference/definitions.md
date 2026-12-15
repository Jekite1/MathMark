# Definitions

## Syntax

A definition is an inline code span whose content is an assignment:

```markdown
`<name> = <expression>`
```

The expression may be followed by a target unit:

```markdown
`<name> = <expression> -> <unit>`
```

### Examples

```markdown
`b = 12.5 m`
`mu = 0.385`
`g = 9.81 m/s^2`
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`
```

## What renders

A definition renders as a formula block with, top to bottom:

1. `<name> = <formula>` — the name and the typeset formula.
2. `= <substituted formula>` — the same formula with every variable replaced
   by its value (shown when substitution is enabled).
3. `= <result>` — the computed value, in the target unit if one was given.

`mu = 0.385` has no variables to substitute, so only the name, formula and
result are shown.

## Name rules

- A name is a sequence of letters and digits.
- Names may end in digits for numbered variables: `H1`, `H2`, `T1`.
- Names are case-sensitive.
- A name may not collide with a function or the constant `pi`.

## Target unit

The `-> unit` part converts the result into that unit for display. It must be
compatible with the expression's dimension. If omitted, the result is shown in
the expression's natural units.

## Forward references

A definition may reference variables that are defined **later** in the
document. Definitions are evaluated in dependency order, not in file order.

```markdown
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`

`b = 12.5 m`
```

## The constant `pi`

`pi` is predefined and needs no definition:

```markdown
`area = pi * r^2 -> m^2`
```

## Errors

A definition with a problem (unknown name, dimension mismatch, circular
dependency) produces a diagnostic instead of a value. Other definitions still
render. See [Diagnostics](../05-reference/diagnostics.md).

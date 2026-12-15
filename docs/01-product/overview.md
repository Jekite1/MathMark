# What is MathMark?

MathMark is a **calculation notebook for engineers and scientists**. It lets
you write calculations the way you already write technical documents — as
readable, structured text — while the tool keeps the numbers live and correct.

## The problem it solves

Traditional calculation workflows separate the *thinking* from the *computing*:

- A spreadsheet recalculates instantly but hides the reasoning: formulas live
  in cells, units are implicit or missing, and the file is not readable as a
  document.
- A written report explains the reasoning but freezes the numbers: change one
  input and every downstream number, table and chart must be updated by hand.
- Engineering calculations care about **physical units** (metres, kilograms,
  pascals) and about **dependencies** (this value feeds that value), which
  neither plain documents nor spreadsheets handle naturally.

MathMark closes the gap: one document that is **both** a readable engineering
report **and** a live, unit-aware calculation.

## Core ideas

1. **The document is the source of truth.**
   A MathMark document is a single plain-text file (`.calc.md`) in standard
   Markdown. It reads naturally, renders in any Markdown viewer, and diffs
   cleanly in Git.

2. **Calculations are written as text, not buried in cells.**
   A definition is simply `` `Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s` ``.
   You read the formula as prose; MathMark evaluates it.

3. **Units are first-class.**
   Every value carries a physical unit, conversions are automatic, and a
   dimension mismatch is reported as an error rather than silently producing a
   meaningless number.

4. **Everything stays in sync.**
   Change an input and all dependent definitions, table cells and plots update
   automatically — no manual refresh, no stale numbers.

5. **Publishable output.**
   The same document can be exported to HTML, PDF, LaTeX, Typst or SVG for
   reports and sharing.

## Who it is for

- Engineers doing design calculations, feasibility studies and hand-offs.
- Scientists and students producing reproducible, reviewable calculations.
- Teams that want calculations under version control alongside their reports.

## A glance at a document

```markdown
# Broad-crested weir discharge capacity

Crest width:
`b = 12.5 m`

Head over the crest:
`H = 2.4 m`

Discharge coefficient:
`mu = 0.385`

The discharge is:
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`

| H [m] | Q [m^3/s] |
| :--- | :--- |
| 0.5 | `= mu * b * sqrt(2 * g) * A2^(3/2)` |
| 1.0 | `= mu * b * sqrt(2 * g) * A3^(3/2)` |

@plot(Q(H), H = 0..3 m)
```

The heading and prose render as text, the definitions render as typeset
formulas with computed results, the table renders as a live grid, and the
`@plot` line renders as a chart.

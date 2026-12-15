# Glossary

Terms used throughout the documentation and the product.

## Document

**Document**
: A single `.calc.md` file containing prose, definitions, tables and plots.

**Block**
: A top-level element of a document: a heading, a paragraph, a definition, a
table or a plot.

**Source**
: The raw `.calc.md` text, exactly as written by the user. The source is the
authoritative, version-controlled representation of the document.

**Projection / Rendered view**
: The formatted, computed presentation of a document: typeset formulas, live
tables and charts, derived from the source.

## Calculation

**Definition**
: A named value assignment, written as `` `name = expression` ``. A definition
binds a name to an expression, optionally with a target unit.

**Variable**
: A name bound by a definition and usable in other expressions.

**Expression**
: A formula built from numbers, units, variables, cell references, functions
and operators, for example `mu * b * sqrt(2 * g) * H^(3/2)`.

**Evaluation**
: Computing the value (magnitude and unit) of an expression.

**Substitution**
: Replacing variables in a formula with their current values, shown so the
reader can follow the arithmetic.

**Target unit**
: The unit written after `->` in a definition or table column, into which the
result is converted for display.

**Dependency**
: A relationship where one definition or cell uses another. Dependencies
determine evaluation order and what must recalculate when a value changes.

**Circular dependency**
: A set of definitions that depend on each other in a loop. Circular
dependencies are reported as errors and produce no value.

**Diagnostic**
: A message reporting a problem in the document (a syntax error, a dimension
mismatch, a circular dependency), shown near the affected content without
hiding the rest of the document.

## Units

**Quantity**
: A value that has both a magnitude and a physical unit, for example `12.5 m`.

**Magnitude**
: The numeric part of a quantity.

**Unit**
: The physical unit of a quantity (`m`, `kg`, `Pa`, …).

**Dimension**
: The physical nature of a quantity — length, mass, time, etc. — independent of
the unit chosen to express it.

**Unit expression**
: A compound unit written with `*`, `/` and `^`, for example `m^3/s`.

**Conversion**
: Expressing the same quantity in a different but compatible unit.

**Affine unit**
: A unit with a scale and an offset, such as degrees Celsius or Fahrenheit,
where zero is not the physical zero.

**Scalar**
: A dimensionless number (no unit), used for ratios, counts and the arguments
of functions such as `sin`.

## Tables and plots

**Explicit table**
: A Markdown table written by hand, with header cells like `name [unit]` and
data cells that are literals or formulas.

**Generated table**
: A table produced by a `@table` directive that sweeps an independent variable
and computes column formulas at each step.

**Column**
: A vertical series of a table with a name and an optional unit.

**Cell**
: One intersection of a row and a column.

**Cell reference**
: A reference to another cell, by column and row (`A2`) or by column within the
current row (`@H`).

**Independent variable / sweep variable**
: The variable of a generated table or plot that is varied over a range.

**Plot**
: A chart produced from an expression or from table columns.

## Formatting and presentation

**Alignment**
: Horizontal placement of text or a table: left, centre, right or justified.

**Table layout**
: How a table sizes itself: hug (fit content), fill (fill width) or fixed
(equal fixed columns).

**Directive**
: A line beginning with `@` that instructs MathMark to produce computed
content, such as `@plot(...)`.

**Presentation hint**
: An HTML comment beginning with `@` that sets alignment or table layout,
invisible to other Markdown tools.

## Import and export

**Import**
: Converting an external document (TXT, CSV, DOCX, XLSX, PDF) into `.calc.md`
source.

**Export**
: Producing a finished representation of a document — HTML, PDF, LaTeX, Typst
or SVG.

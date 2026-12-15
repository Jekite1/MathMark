# Product requirements

This is the product-level requirement set for MathMark. It states *what* the
product must do and the qualities it must have, without prescribing *how* it is
built.

## Functional requirements

### Documents

- **FR-DOC-1.** A document is a single plain-text file using the `.calc.md`
  extension, encoded as UTF-8.
- **FR-DOC-2.** A document contains standard Markdown (headings, paragraphs,
  lists, emphasis, links, code) plus the MathMark extensions defined in the
  [DSL reference](../04-dsl-reference/).
- **FR-DOC-3.** The document can be created, opened, saved and stored anywhere
  on the filesystem, including version-control repositories.
- **FR-DOC-4.** The user is warned before losing unsaved changes.

### Definitions and evaluation

- **FR-DEF-1.** A definition assigns a name to an expression with an optional
  physical unit.
- **FR-DEF-2.** Definitions may reference other definitions in any order;
  dependencies are resolved automatically.
- **FR-DEF-3.** Changing a definition recalculates everything that depends on
  it.
- **FR-DEF-4.** A circular dependency produces a clear diagnostic and does not
  produce a value.
- **FR-DEF-5.** A definition can specify a target unit; the result is converted
  into that unit for display.

### Units

- **FR-UNIT-1.** Every physical quantity has a unit; the tool tracks the
  dimensions of every value.
- **FR-UNIT-2.** Compatible units convert automatically; incompatible units are
  rejected with a diagnostic.
- **FR-UNIT-3.** Affine temperature scales (Celsius, Fahrenheit) are supported,
  including correct handling of differences.
- **FR-UNIT-4.** The supported units and prefixes are documented and stable (see
  [units catalog](../05-reference/units-catalog.md)).

### Tables

- **FR-TBL-1.** A table has typed columns, each with an optional unit, and rows
  of literal values or formulas.
- **FR-TBL-2.** A cell formula can reference other cells by column and row.
- **FR-TBL-3.** A generated table sweeps an independent variable over a range
  and computes each column formula at every step.
- **FR-TBL-4.** Generated tables support multi-level (grouped) column headers.
- **FR-TBL-5.** Table layout (fit-to-content, fill, fixed) and alignment are
  controllable per table.

### Plots

- **FR-PLT-1.** A plot can be defined from an expression over a range.
- **FR-PLT-2.** A plot can be defined from columns of a generated table.
- **FR-PLT-3.** Plots render as crisp vector graphics on screen and in exports.
- **FR-PLT-4.** Plot axes reflect the units of the underlying data.

### Formatting and presentation

- **FR-FMT-1.** Prose supports bold, italic, inline code, strikethrough,
  underline, superscript, subscript and per-character font size.
- **FR-FMT-2.** Headings and paragraphs can be aligned left, centre, right or
  justified.
- **FR-FMT-3.** Text formatting and alignment are stored in the document source,
  not in a separate style sheet.

### Files and import

- **FR-IMP-1.** The app can import plain text (`.txt`, `.md`), CSV (`.csv`),
  Word (`.docx`), Excel (`.xlsx`) and PDF (`.pdf`) documents.
- **FR-IMP-2.** Imported content can be opened as a new document or inserted
  into the current document.
- **FR-IMP-3.** Imported tables are converted into MathMark tables; imported
  text becomes paragraphs; headings and structure are preserved where the
  source format provides them.

### Export

- **FR-EXP-1.** A document can be exported to HTML.
- **FR-EXP-2.** A document can be exported to PDF.
- **FR-EXP-3.** A document can be exported to LaTeX source.
- **FR-EXP-4.** A document can be exported to Typst source.
- **FR-EXP-5.** Individual plots can be exported as SVG.

### Search

- **FR-SRC-1.** The user can search the document text, including case-sensitive
  matching.
- **FR-SRC-2.** Search matches are highlighted and navigable.
- **FR-SRC-3.** The user can replace one match or all matches.

## Non-functional requirements

- **NFR-1 (Responsiveness).** Typing and edits produce visible results with no
  perceptible lag for documents of typical engineering size.
- **NFR-2 (Correctness).** Numeric results match standard engineering
  calculations, including unit conversions and temperature arithmetic.
- **NFR-3 (Accessibility).** Text and controls maintain comfortable contrast in
  every bundled theme, for light and dark appearances alike.
- **NFR-4 (Localisation).** The interface is available in English and Russian
  and follows the system language.
- **NFR-5 (Privacy).** Version 1 performs no network communication and no
  telemetry.
- **NFR-6 (Portability).** Documents behave identically across supported
  operating systems; exports are deterministic given the same source.
- **NFR-7 (Discoverability).** Every action is reachable through the interface
  (toolbar, menu or both) and, where it matters, a keyboard shortcut.

## Out of scope for version 1

- Collaborative (multi-user) editing.
- Cloud storage or synchronization.
- Animated or interactive (on-screen manipulation) charts.
- Native spreadsheet files (`.xls`, `.xlsx`) as a *saved* output format — Excel
  is an import source, not an export target.
- Optical character recognition (OCR) for scanned PDFs.

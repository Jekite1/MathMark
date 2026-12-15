# MathMark Documentation

Welcome to the MathMark documentation. MathMark is a cross-platform
engineering calculation notebook: documents are plain, human-readable and
Git-friendly Markdown files with the `.calc.md` extension, extended with
first-class physical units, reactive tables and declarative plots.

This documentation describes **what MathMark does and how to use it** — the
product requirements, the concepts and the syntax of the `.calc.md` format. It
intentionally contains no implementation details.

## How to read these docs

| Directory | What it contains |
| --- | --- |
| [`01-product/`](01-product/) | What MathMark is, its goals, principles, requirements and glossary. |
| [`02-getting-started/`](02-getting-started/) | Installation, first document, and a tour of the interface. |
| [`03-user-guide/`](03-user-guide/) | How-to guides for editing, formulas, tables, plots, units, formatting, files, import, export and settings. |
| [`04-dsl-reference/`](04-dsl-reference/) | The complete `.calc.md` syntax reference — every construct and what it renders. |
| [`05-reference/`](05-reference/) | Reference tables: functions, operators, units and diagnostics. |
| [`06-workflows/`](06-workflows/) | End-to-end worked examples. |

## Recommended path

1. Start with [`01-product/overview.md`](01-product/overview.md) to understand
   what MathMark is and who it is for.
2. Follow [`02-getting-started/first-document.md`](02-getting-started/first-document.md)
   to create your first calculation.
3. Use [`04-dsl-reference/`](04-dsl-reference/) as the authoritative syntax
   reference while writing documents.
4. Consult [`05-reference/`](05-reference/) for the exact list of functions,
   operators and units.

## Document conventions

- **Definitions** are inline code spans of the form `` `name = expression` ``.
- **Directives** are lines beginning with `@`, for example `@plot(...)`.
- **Presentation hints** are HTML comments beginning with `@`, for example
  `<!-- @align center -->`.
- Code blocks show the literal `.calc.md` source; rendered output is described
  in prose and, where helpful, shown alongside.
- Angle brackets like `<value>` mark placeholders you replace with your own
  values.

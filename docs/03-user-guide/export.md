# Export

A document can be exported to several formats. Exports use the same data and
meaning as the on-screen sheet, so a table or plot that looks right on screen
is exported faithfully.

## Formats

| Format | Purpose |
| --- | --- |
| **HTML** | A self-contained web page for sharing in a browser. |
| **PDF** | A print-ready document. |
| **LaTeX** | A `.tex` source file, with tables (including grouped headers) and plots (as `pgfplots` figures). |
| **Typst** | A Typst source document, with tables and vector plots. |
| **SVG** | Individual plots as vector graphics for embedding elsewhere. |

## What is exported

- Headings and paragraphs, with their alignment and inline formatting.
- Definitions as typeset formulas (name, formula, result).
- Tables with their column units and any grouped (multi-level) headers.
- Plots as vector graphics.

## Using the command line

MathMark also ships a command-line tool for automation and CI. For a document
`weir.calc.md`:

```sh
mathmark export weir.calc.md    # self-contained HTML
mathmark typst  weir.calc.md    # Typst document
mathmark latex  weir.calc.md    # LaTeX document
mathmark plot   weir.calc.md    # plots as SVG
```

(Substitute `mathmark` with the exact command name for your build; see the
project README.)

## Tips

- Review the sheet first: diagnostics indicate content that will not export
  with a computed value.
- Export from the same document you view, so screen and output always agree.

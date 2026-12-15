# Text formatting and presentation

Formatting is stored in the document source, so it travels with the file and
diff cleanly in Git. It uses standard Markdown where possible and MathMark's
small extensions where Markdown has nothing suitable.

## Inline formatting

| You write | It renders as |
| --- | --- |
| `**bold**` | **bold** |
| `*italic*` | *italic* |
| `` `code` `` | `inline code` |
| `~~strike~~` | ~~strikethrough~~ |
| `<u>underline</u>` | underlined |
| `<sup>sup</sup>` | superscript |
| `<sub>sub</sub>` | subscript |
| `<span style="font-size:18px">big</span>` | text at the given size |

### Per-character font size

To change the size of a specific run of text, wrap it in a font-size span:

```markdown
A `<span style="font-size:24px">large</span>` word.
```

The size is given in `px`, `pt`, `em` or `%`. In the editor, select the text
and choose a size from the toolbar (or the inline editor's formatting bar) to
apply this automatically.

## Applying formatting from the toolbar

Select text (in the source editor or the inline text editor), then click:

- **B** bold, **I** italic, **U** underline, **S** strikethrough, **</>** inline code;
- the **size** drop-down for font size;
- **H1 / H2 / H3** to turn the current line into a heading;
- **•** bullet list, **1.** numbered list, **❝** quote.

## Alignment

Align headings and paragraphs left, centre, right or justified. Alignment is
written as an invisible comment directly above the block:

```markdown
<!-- @align center -->
# Centered heading
```

Values are `left` (default), `center`, `right` and `justify`. In the toolbar,
use the four alignment buttons; in the inline text editor, use the alignment
buttons in the formatting bar.

## Table layout and alignment

Tables can control their width behaviour and placement with a comment directly
above the table:

```markdown
<!-- @table layout=fixed align=right -->
| H [m] | Q [m^3/s] |
| :--- | :--- |
| 0.5 | 1.2 |
```

- **layout** — `hug` (default, shrink to fit the content), `fill` (fill the
  available width), `fixed` (fill the width with equal fixed columns).
- **align** — `left` (default), `center`, `right`.

A small toolbar appears above each table in the sheet so you can switch these
settings with one click.

## Lists and quotes

Standard Markdown lists and quotes are supported:

```markdown
- first item
- second item

1. step one
2. step two

> A quoted remark.
```

## Headings

Six heading levels are available with one to six `#` characters. Headings
structure the document and are reflected in exports.

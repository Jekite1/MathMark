# Text formatting (DSL)

Inline formatting applies to prose (headings, paragraphs, list items, quotes).
Only definitions, table formula cells, generated-table columns and plot
expressions render as typeset math; everything else is text.

## Markdown emphasis

| Syntax | Result |
| --- | --- |
| `**bold**` | bold |
| `*italic*` | italic |
| `` `code` `` | inline code |
| `~~strike~~` | strikethrough |

## Inline HTML (allow-listed)

A small set of inline HTML is supported in prose:

| Syntax | Result |
| --- | --- |
| `<u>text</u>` | underline |
| `<s>text</s>` | strikethrough |
| `<sup>text</sup>` | superscript |
| `<sub>text</sub>` | subscript |

## Per-character font size

Wrap a run of text in a font-size span:

```markdown
<span style="font-size:18px">bigger</span>
```

The size value is a number followed by one of `px`, `pt`, `em` or `%`:

```markdown
<span style="font-size:1.4em">relative</span>
```

Only the `font-size` style is interpreted; other span styles are not rendered.

## Writing these from the editor

The toolbar and the inline editor's formatting bar insert these markers around
the current selection, so you normally do not type them by hand. Select text,
then choose bold, italic, underline, strikethrough, code or a font size.

## Nesting and limits

- Bold, italic and code can be combined in the usual Markdown way, for example
  `**bold with `code`**`.
- Font-size spans apply to the text between the opening and closing tags and
  are not carried into other blocks.

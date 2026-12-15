# Document structure

## Overview

A document is a sequence of blocks:

- headings;
- paragraphs;
- lists and quotes;
- definitions;
- tables (explicit or generated);
- plots;
- directives and presentation hints.

Blocks are separated by blank lines in the usual Markdown way.

## Headings

```markdown
# Level 1
## Level 2
### Level 3
#### Level 4
##### Level 5
###### Level 6
```

One to six `#` characters, followed by a space and the heading text. Headings
render as bold, sized text and structure the document and its exports.

## Paragraphs

Consecutive non-blank lines form a paragraph. Paragraphs render as flowing
text. See [Text formatting](text-formatting.md) for inline styling.

## Lists

```markdown
- item
- item

1. first
2. second
```

## Quotes

```markdown
> A quoted remark.
```

## Comments

A line that is an HTML comment is ignored when rendering:

```markdown
<!-- this is a note to myself -->
```

Comments beginning with `@` are **presentation hints** and carry meaning — see
[Directives](directives.md).

## Fenced code blocks

An ordinary fenced code block (any language) is preserved as a code block.

A fenced block with the language `calc` contains one definition per line, so a
group of definitions can be written without wrapping each in backticks:

````markdown
```calc
b = 12.5 m
H = 2.4 m
mu = 0.385
```
````

The lines inside behave exactly like inline `\`name = expression\`` definitions.

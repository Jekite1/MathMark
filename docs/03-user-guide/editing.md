# Editing documents

## Working with views

Choose the view that matches the task:

- Write raw source in **Source**.
- Write while watching the result in **Split** (drag the divider to resize).
- Read or polish in **Sheet**.

## Editing text

Headings and paragraphs are ordinary Markdown:

```markdown
# Heading 1
## Heading 2
### Heading 3

A paragraph of text.
```

In the **Sheet** view, click a heading or paragraph to edit it in place. Press
**Enter** to commit, **Esc** to cancel, and use the formatting bar above the
editor to style the selection (see [Formatting](formatting.md)).

## Editing definitions

A definition is an inline code span. In the **Sheet** view, click a definition
to open a floating editor where you can change its name, formula and target
unit. Press **Cmd/Ctrl+Enter** to apply or **Esc** to close.

```markdown
`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`
```

## Editing table cells

Click a table cell to edit it. A literal cell opens a plain value editor; a
formula cell opens a formula editor. See [Tables](tables.md).

## Find and replace

Press **Cmd/Ctrl+F** to open the find bar:

- Type a query to search. Matches are highlighted in the source.
- **Enter** / **Shift+Enter** moves to the next / previous match.
- **Aa** toggles case-sensitive matching.
- Type a replacement and press **Replace** for the current match or **All** to
  replace every match.
- **Esc** closes the bar.

Find also matches the *computed values* of definitions, so you can locate a
definition by its numeric result.

## Keyboard shortcuts

| Shortcut | Action |
| --- | --- |
| `Cmd/Ctrl+F` | Find |
| `Cmd/Ctrl+B` | Bold the selection |
| `Cmd/Ctrl+I` | Italicise the selection |
| `Cmd/Ctrl+Shift+I` | Import into the current document |
| `Cmd/Ctrl+1 / 2 / 3` | Source / Split / Sheet view |
| `Cmd/Ctrl+=` / `Cmd/Ctrl+-` | Increase / decrease sheet text size |
| `Cmd/Ctrl+,` | Open settings |

## Smart backtick pairing

Typing a backtick in the source editor inserts a pair and places the cursor
between them, so writing a definition or inline code is one keystroke. When the
cursor is already inside backticks, typing a backtick closes the span instead.
Selecting text and typing a backtick wraps the selection.

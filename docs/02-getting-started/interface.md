# A tour of the interface

The MathMark window is organised into a toolbar and a document area.

## Views (Source / Split / Sheet)

The view switcher in the toolbar chooses how the document is shown:

- **Source** — only the raw `.calc.md` text editor.
- **Split** — the source editor on the left, the rendered document on the
  right, with a draggable divider between them.
- **Sheet** — only the rendered document (the "sheet").

Use **Source** when writing, **Split** to see both, and **Sheet** to read the
finished result.

## Toolbar

The toolbar groups the most-used actions:

- **View switcher** — Source / Split / Sheet.
- **Formulas** — a library of ready-made formula snippets you can insert.
- **Formatting** — bold, italic, underline, strikethrough, inline code, font
  size, headings, lists, quote and alignment (see
  [Formatting](../03-user-guide/formatting.md)).
- **Table** — opens a small builder that generates a table for you.
- **Import** — inserts an external document (TXT, CSV, DOCX, XLSX, PDF) into
  the current document.
- **File viewer** — toggles the sidebar that browses folders.
- **Output font** — a searchable field to choose the font used in the rendered
  sheet.
- **Settings** — themes, fonts, sizes and preferences (see
  [Settings](../03-user-guide/settings.md)).

## The editor

The source editor shows the `.calc.md` text with light visual hints: variables,
functions, units and cell references are colour-coded so the structure of a
formula is easy to read. A red wavy underline marks a problem in the source.

## The sheet

The rendered sheet shows:

- headings and paragraphs with formatting;
- definitions as typeset formulas with substituted values and results;
- live tables;
- plots as vector graphics.

Diagnostics (errors) appear at the top of the sheet and near the affected
content. The rest of the document keeps rendering when a single formula fails.

## Editing in place

- Click a heading, paragraph, definition, formula or table cell to edit it.
  Definitions and formulas open a small floating editor; text opens an inline
  editor with a formatting bar.

## Sidebar (file viewer)

The sidebar button opens a folder tree starting from the current file's folder.
Click a folder to expand it, click a file to open it.

## Find bar

Press **Cmd/Ctrl+F** to open find. It supports case-sensitive matching,
previous/next navigation, and replace / replace all. See
[Find and replace](../03-user-guide/editing.md#find-and-replace).

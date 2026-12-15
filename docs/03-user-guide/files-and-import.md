# Files and import

## Opening and saving

- **Open** (`Cmd/Ctrl+O`) opens a `.calc.md` or `.md` document.
- **Save** (`Cmd/Ctrl+S`) writes the current document; a new document asks for
  a location first.
- The path in the toolbar shows the current file, with a dot when there are
  unsaved changes.

## The sidebar (file viewer)

Click the folder icon in the toolbar to open a folder tree starting from the
current file's folder. Expand folders and click files to open them.

## Importing documents

MathMark can import external files and turn them into `.calc.md` content.

| Format | Extension | What is imported |
| --- | --- | --- |
| Plain text | `.txt` | Text becomes paragraphs. |
| Markdown | `.md` | Opened directly as a document. |
| CSV | `.csv` | Rows become a table. |
| Word | `.docx` | Paragraphs become text; tables become MathMark tables. |
| Excel | `.xlsx` | Each worksheet becomes a table. |
| PDF | `.pdf` | Extracted text becomes paragraphs. |

Notes:

- PDF import extracts *text*. Scanned PDFs without a text layer cannot be
  converted (no OCR).
- Import preserves structure where the source format has it; purely visual
  formatting is not carried over.

### Two ways to import

1. **As a new document** — use **Open** and choose an importable file. It opens
   as a fresh, unsaved `.calc.md` document.
2. **Into the current document** — click **Import** in the toolbar, or use
   **File → Import into Document…** (`Cmd/Ctrl+Shift+I`). The converted content
   is inserted at the cursor.

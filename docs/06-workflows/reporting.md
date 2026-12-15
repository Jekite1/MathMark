# Workflow: producing a report

Turn a working calculation into a shareable document.

## Goal

Export a calculation so a reviewer can read the reasoning and the results.

## Steps

1. **Structure the document.** Use headings to separate inputs, method,
   results and conclusions. Keep definitions near the prose that explains them.

2. **Check for diagnostics.** Switch to **Sheet** and resolve every diagnostic —
   an unresolved error exports without a computed value.

3. **Format for readability.** Align key headings and choose a table layout
   (`hug` for compact tables, `fill` or `fixed` for wide ones). See
   [Formatting](../03-user-guide/formatting.md).

4. **Choose an export.**

   - **HTML** for a self-contained page to share in a browser.
   - **PDF** for a fixed, print-ready report.
   - **LaTeX** or **Typst** to continue editing the document in a typesetting
     system.

5. **Verify the output.** Open the export and confirm:

   - headings and prose are present and aligned;
   - every definition shows formula and result;
   - tables show column units and grouped headers;
   - plots are sharp vector graphics.

6. **Version the source.** Commit the `.calc.md` file (not the export) to
   version control, so the calculation and the report stay in sync and
   reproducible.

## Automation

For repeated reports (for example in CI), use the command-line export commands
described in [Export](../03-user-guide/export.md).

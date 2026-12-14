//! Export emitters. Iteration 3 emits SVG from computed plot data; Typst and
//! LaTeX emitters consume the same `PlotData` in later iterations.

use mm_plot::PlotData;
use mm_table::EvaluatedTable;
use mm_units::format_number;

/// Wrap a document body in a minimal standalone HTML page.
pub fn page(title: &str, body: &str) -> String {
    format!(
        "<!doctype html>\n<html>\n<head><meta charset=\"utf-8\"><title>{title}</title>\
<style>body{{font-family:system-ui;margin:2rem}}table{{border-collapse:collapse;margin:1rem 0}}\
th,td{{border:1px solid #ccc;padding:4px 8px;text-align:right}}th{{background:#f5f5f5}}\
</style></head>\n<body>\n<h1>{title}</h1>\n{body}\n</body>\n</html>\n"
    )
}

/// Render an evaluated table as HTML, including multi-level headers (group
/// `colspan`s are computed automatically — no manual merging).
pub fn table_html(table: &EvaluatedTable) -> String {
    let mut s = String::from("<table>\n");
    for level in &table.header_levels {
        s.push_str("<tr>");
        let mut col = 0usize;
        for group in level {
            while col < group.start {
                s.push_str("<th></th>");
                col += 1;
            }
            s.push_str(&format!(
                "<th colspan=\"{}\">{}</th>",
                group.end - group.start,
                escape(&group.label)
            ));
            col = group.end;
        }
        while col < table.columns.len() {
            s.push_str("<th></th>");
            col += 1;
        }
        s.push_str("</tr>\n");
    }
    s.push_str("<tr>");
    for c in &table.columns {
        let unit = c.unit.map(|u| format!(" [{}]", u.dim)).unwrap_or_default();
        s.push_str(&format!("<th>{}{}</th>", escape(&c.name), escape(&unit)));
    }
    s.push_str("</tr>\n");
    for row in &table.rows {
        s.push_str("<tr>");
        for cell in row {
            match cell {
                Some(q) => s.push_str(&format!("<td>{}</td>", escape(&q.to_string()))),
                None => s.push_str("<td></td>"),
            }
        }
        s.push_str("</tr>\n");
    }
    s.push_str("</table>\n");
    s
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

/// Render an evaluated table as a flat Typst table.
pub fn typst_table(table: &EvaluatedTable) -> String {
    let ncols = table.columns.len();
    let mut cells = Vec::new();
    for c in &table.columns {
        let unit = c.unit.map(|u| format!(" [{}]", u.dim)).unwrap_or_default();
        cells.push(format!("[*{}{}*]", c.name, unit));
    }
    for row in &table.rows {
        for cell in row {
            match cell {
                Some(q) => cells.push(format!("[{}]", q)),
                None => cells.push("[]".to_string()),
            }
        }
    }
    format!(
        "#table(\n  columns: {ncols},\n  {},\n)\n",
        cells.join(",\n  ")
    )
}

/// Assemble a Typst document from definitions and tables.
pub fn typst_document(
    title: &str,
    definitions: &[(String, String)],
    tables: &[EvaluatedTable],
) -> String {
    let mut out = format!("= {title}\n\n");
    if !definitions.is_empty() {
        out.push_str("== Definitions\n\n");
        for (name, value) in definitions {
            out.push_str(&format!("- *{name}* = {value}\n"));
        }
        out.push('\n');
    }
    for t in tables {
        out.push_str(&typst_table(t));
        out.push('\n');
    }
    out
}

/// Render a plot as a standalone SVG document.
pub fn svg(plot: &PlotData, width: f64, height: f64) -> String {
    let pad_left = 64.0;
    let pad_bottom = 48.0;
    let pad_top = 24.0;
    let pad_right = 24.0;

    let x_min = plot.x_axis.min;
    let x_max = plot.x_axis.max;
    let y_min = plot.y_axis.min;
    let y_max = plot.y_axis.max;

    let dx = if x_max == x_min { 1.0 } else { x_max - x_min };
    let dy = if y_max == y_min { 1.0 } else { y_max - y_min };

    let plot_w = width - pad_left - pad_right;
    let plot_h = height - pad_top - pad_bottom;
    let sx = |x: f64| pad_left + (x - x_min) / dx * plot_w;
    let sy = |y: f64| height - pad_bottom - (y - y_min) / dy * plot_h;

    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{width}\" height=\"{height}\" viewBox=\"0 0 {width} {height}\">\n"
    ));
    out.push_str("  <style>text{font-family:system-ui;font-size:11px;fill:#444}.axis{stroke:#888;stroke-width:1}.tick{stroke:#ccc;stroke-width:1}.line{fill:none;stroke:#2563eb;stroke-width:2}</style>\n");
    out.push_str(&format!(
        "  <rect x=\"{pad_left}\" y=\"{pad_top}\" width=\"{plot_w}\" height=\"{plot_h}\" fill=\"none\" class=\"axis\"/>\n"
    ));

    // X ticks and labels.
    for t in &plot.x_axis.ticks {
        let x = sx(*t);
        out.push_str(&format!(
            "  <line x1=\"{x}\" y1=\"{}\" x2=\"{x}\" y2=\"{}\" class=\"tick\"/>\n",
            height - pad_bottom,
            height - pad_bottom + 4.0
        ));
        out.push_str(&format!(
            "  <text x=\"{x}\" y=\"{}\" text-anchor=\"middle\">{}</text>\n",
            height - pad_bottom + 16.0,
            format_number(*t)
        ));
    }
    // Y ticks and labels.
    for t in &plot.y_axis.ticks {
        let y = sy(*t);
        out.push_str(&format!(
            "  <line x1=\"{}\" y1=\"{y}\" x2=\"{}\" y2=\"{y}\" class=\"tick\"/>\n",
            pad_left - 4.0,
            pad_left
        ));
        out.push_str(&format!(
            "  <text x=\"{}\" y=\"{y}\" text-anchor=\"end\" dy=\"0.35em\">{}</text>\n",
            pad_left - 8.0,
            format_number(*t)
        ));
    }

    // Axis labels.
    out.push_str(&format!(
        "  <text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>\n",
        pad_left + plot_w / 2.0,
        height - 8.0,
        plot.x_axis.label
    ));
    out.push_str(&format!(
        "  <text x=\"16\" y=\"{}\" text-anchor=\"middle\" transform=\"rotate(-90 16 {})\">{}</text>\n",
        pad_top + plot_h / 2.0,
        pad_top + plot_h / 2.0,
        plot.y_axis.label
    ));

    // Series polyline.
    let points: Vec<String> = plot
        .series
        .points
        .iter()
        .map(|(x, y)| format!("{:.2},{:.2}", sx(*x), sy(*y)))
        .collect();
    out.push_str(&format!(
        "  <polyline points=\"{}\" class=\"line\"/>\n",
        points.join(" ")
    ));

    out.push_str("</svg>\n");
    out
}

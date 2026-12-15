//! Export emitters: SVG, self-contained HTML, Typst (with CeTZ plots) and
//! LaTeX (with pgfplots plots), all consuming the same evaluated data.

use mm_plot::PlotData;
use mm_table::EvaluatedTable;
use mm_units::{format_number, Quantity, UnitExpr, DIM_COUNT};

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
        let unit = c.unit.map(|u| format!(" [{}]", u)).unwrap_or_default();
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

fn axis_label(axis: &mm_plot::Axis) -> String {
    if axis.unit.is_scalar() {
        axis.label.clone()
    } else {
        format!("{} [{}]", axis.label, axis.unit)
    }
}

/// Render an evaluated table as a flat Typst table.
pub fn typst_table(table: &EvaluatedTable) -> String {
    let ncols = table.columns.len();
    let mut cells = Vec::new();
    for c in &table.columns {
        let unit = c.unit.map(|u| format!(" [{}]", u)).unwrap_or_default();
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

/// Assemble a Typst document from definitions, tables and plots (CeTZ).
pub fn typst_document(
    title: &str,
    definitions: &[(String, String)],
    tables: &[EvaluatedTable],
    plots: &[PlotData],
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
    for p in plots {
        out.push_str(&typst_plot(p));
        out.push('\n');
    }
    out
}

fn typst_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' | '[' | ']' | '#' | '$' | '_' | '*' | '`' | '<' | '>' | '@' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

fn axis_label_text(axis: &mm_plot::Axis) -> String {
    let label = typst_escape(&axis.label);
    if axis.unit.is_scalar() {
        label
    } else {
        let unit = typst_escape(&axis.unit.to_string());
        format!("{label} \\[{unit}\\]")
    }
}

/// Render a plot as a CeTZ canvas (`@preview/cetz`). The canvas draws axes,
/// ticks, labels and the series polyline explicitly so it works across CeTZ
/// versions without relying on the experimental plot API.
pub fn typst_plot(plot: &PlotData) -> String {
    let x_min = plot.x_axis.min;
    let x_max = plot.x_axis.max;
    let y_min = plot.y_axis.min;
    let y_max = plot.y_axis.max;
    let dx = if x_max == x_min { 1.0 } else { x_max - x_min };
    let dy = if y_max == y_min { 1.0 } else { y_max - y_min };
    let (x0, y0, w, h) = (1.2_f64, 1.0_f64, 8.4_f64, 4.6_f64);
    let sx = |x: f64| x0 + (x - x_min) / dx * w;
    let sy = |y: f64| y0 + (y - y_min) / dy * h;

    let mut out = String::new();
    out.push_str("#import \"@preview/cetz:0.3.1\": canvas\n");
    out.push_str("#figure(\n  canvas({\n    import cetz.draw: *\n");
    out.push_str(&format!(
        "    let x0 = {x0}\n    let y0 = {y0}\n    let w = {w}\n    let h = {h}\n"
    ));
    out.push_str(&format!(
        "    let xmin = {x_min}\n    let xmax = {x_max}\n    let ymin = {y_min}\n    let ymax = {y_max}\n"
    ));
    out.push_str("    // Axes\n");
    out.push_str("    line((x0, y0), (x0 + w, y0), stroke: 0.6pt)\n");
    out.push_str("    line((x0, y0), (x0, y0 + h), stroke: 0.6pt)\n");
    for t in &plot.x_axis.ticks {
        let x = sx(*t);
        out.push_str(&format!("    line(({x:.3}, y0), ({x:.3}, y0 - 0.08))\n"));
        out.push_str(&format!(
            "    content(({x:.3}, y0 - 0.2), [{}], anchor: \"north\")\n",
            format_number(*t)
        ));
    }
    for t in &plot.y_axis.ticks {
        let y = sy(*t);
        out.push_str(&format!("    line((x0, {y:.3}), (x0 - 0.08, {y:.3}))\n"));
        out.push_str(&format!(
            "    content((x0 - 0.14, {y:.3}), [{}], anchor: \"east\")\n",
            format_number(*t)
        ));
    }
    out.push_str(&format!(
        "    content((x0 + w / 2, 0.25), [{}])\n",
        axis_label_text(&plot.x_axis)
    ));
    out.push_str(&format!(
        "    content((0.1, y0 + h / 2), [{}])\n",
        axis_label_text(&plot.y_axis)
    ));
    let path: Vec<String> = plot
        .series
        .points
        .iter()
        .map(|(x, y)| format!("({:.3}, {:.3})", sx(*x), sy(*y)))
        .collect();
    if !path.is_empty() {
        out.push_str(&format!(
            "    line({}, stroke: 1.2pt + rgb(\"#2563eb\"))\n",
            path.join(", ")
        ));
    }
    out.push_str("  }),\n  caption: [Plot],\n)\n");
    out
}

fn latex_escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    for ch in text.chars() {
        match ch {
            '\\' => out.push_str("\\textbackslash{}"),
            '{' => out.push_str("\\{"),
            '}' => out.push_str("\\}"),
            '$' => out.push_str("\\$"),
            '&' => out.push_str("\\&"),
            '#' => out.push_str("\\#"),
            '^' => out.push_str("\\textasciicircum{}"),
            '_' => out.push_str("\\_"),
            '%' => out.push_str("\\%"),
            '~' => out.push_str("\\textasciitilde{}"),
            '<' => out.push_str("\\textless{}"),
            '>' => out.push_str("\\textgreater{}"),
            _ => out.push(ch),
        }
    }
    out
}

/// Unit dimension in LaTeX math mode, e.g. `\mathrm{m^{3}/s}`.
fn latex_unit_dim(dim: mm_units::Dimension) -> String {
    const BASE: [&str; DIM_COUNT] = ["m", "kg", "s", "A", "K", "mol", "cd"];
    let mut num: Vec<String> = Vec::new();
    let mut den: Vec<String> = Vec::new();
    for i in 0..DIM_COUNT {
        let e = dim.0[i];
        let term = |sym: &str, e: f64| {
            if (e - 1.0).abs() < 1e-9 {
                sym.to_string()
            } else {
                format!("{sym}^{{{}}}", format_number(e))
            }
        };
        if e > 0.0 {
            num.push(term(BASE[i], e));
        } else if e < 0.0 {
            den.push(term(BASE[i], -e));
        }
    }
    let num_s = num.join("\\cdot ");
    let den_s = den.join("\\cdot ");
    let body = match (num_s.is_empty(), den_s.is_empty()) {
        (true, true) => String::new(),
        (false, true) => num_s,
        (true, false) => format!("1/{den_s}"),
        (false, false) => format!("{num_s}/{den_s}"),
    };
    format!("\\mathrm{{{body}}}")
}

fn latex_unit_expr(unit: UnitExpr) -> String {
    if unit.is_affine() {
        return format!("\\text{{{}}}", latex_escape(&unit.to_string()));
    }
    if let Some(sym) = mm_units::unit_symbol(unit.dim, unit.scale, unit.offset) {
        return format!("\\mathrm{{{}}}", latex_escape(sym));
    }
    latex_unit_dim(unit.dim)
}

fn latex_quantity(q: &Quantity) -> String {
    let num = format_number(q.magnitude);
    if q.unit.is_scalar() {
        num
    } else {
        format!("{num}\\ {}", latex_unit_expr(q.unit))
    }
}

/// Render an evaluated table as LaTeX `tabular`, preserving multi-level
/// headers with `\multicolumn`.
pub fn latex_table(table: &EvaluatedTable) -> String {
    let ncols = table.columns.len();
    let spec = "r".repeat(ncols);
    let mut out = format!("\\begin{{center}}\n\\begin{{tabular}}{{{spec}}}\n\\hline\n");
    for level in &table.header_levels {
        let mut col = 0usize;
        let mut cells: Vec<String> = Vec::new();
        for group in level {
            while col < group.start {
                cells.push(String::new());
                col += 1;
            }
            let span = group.end - group.start;
            let label = latex_escape(&group.label);
            if span > 1 {
                cells.push(format!("\\multicolumn{{{span}}}{{c}}{{{label}}}"));
            } else {
                cells.push(label);
            }
            col = group.end;
        }
        while col < ncols {
            cells.push(String::new());
            col += 1;
        }
        out.push_str(&cells.join(" & "));
        out.push_str(" \\\\\n\\hline\n");
    }
    let headers: Vec<String> = table
        .columns
        .iter()
        .map(|c| match c.unit {
            Some(unit) => format!(
                "\\textbf{{{}}} [${}$]",
                latex_escape(&c.name),
                latex_unit_expr(unit)
            ),
            None => format!("\\textbf{{{}}}", latex_escape(&c.name)),
        })
        .collect();
    out.push_str(&headers.join(" & "));
    out.push_str(" \\\\\n\\hline\n");
    for row in &table.rows {
        let cells: Vec<String> = row
            .iter()
            .map(|cell| match cell {
                Some(q) => format!("${}$", latex_quantity(q)),
                None => String::new(),
            })
            .collect();
        out.push_str(&cells.join(" & "));
        out.push_str(" \\\\\n");
    }
    out.push_str("\\hline\n\\end{tabular}\n\\end{center}\n");
    out
}

/// Render a plot as a `pgfplots` axis environment.
pub fn latex_plot(plot: &PlotData) -> String {
    let xlabel = match plot.x_axis.unit.is_scalar() {
        true => latex_escape(&plot.x_axis.label),
        false => format!(
            "{}, ${}$",
            latex_escape(&plot.x_axis.label),
            latex_unit_expr(plot.x_axis.unit)
        ),
    };
    let ylabel = match plot.y_axis.unit.is_scalar() {
        true => latex_escape(&plot.y_axis.label),
        false => format!(
            "{}, ${}$",
            latex_escape(&plot.y_axis.label),
            latex_unit_expr(plot.y_axis.unit)
        ),
    };
    let coords: Vec<String> = plot
        .series
        .points
        .iter()
        .map(|(x, y)| format!("({x:.4},{y:.4})"))
        .collect();
    format!(
        "\\begin{{center}}\n\\begin{{tikzpicture}}\n\\begin{{axis}}[\n  width=10cm,\n  height=6cm,\n  xlabel={{{xlabel}}},\n  ylabel={{{ylabel}}},\n]\n\\addplot[blue, thick] coordinates {{\n  {}\n}};\n\\end{{axis}}\n\\end{{tikzpicture}}\n\\end{{center}}\n",
        coords.join(" ")
    )
}

/// Assemble a complete standalone LaTeX document.
pub fn latex_document(
    title: &str,
    definitions: &[(String, String)],
    tables: &[EvaluatedTable],
    plots: &[PlotData],
) -> String {
    let mut out = String::new();
    out.push_str("\\documentclass{article}\n");
    out.push_str("\\usepackage[margin=2cm]{geometry}\n");
    out.push_str("\\usepackage{amsmath}\n");
    out.push_str("\\usepackage{pgfplots}\n");
    out.push_str("\\pgfplotsset{compat=1.18}\n");
    out.push_str(&format!("\\title{{{}}}\n\\date{{}}\n", latex_escape(title)));
    out.push_str("\\begin{document}\n\\maketitle\n");
    if !definitions.is_empty() {
        out.push_str("\\section*{Definitions}\n\\begin{itemize}\n");
        for (name, value) in definitions {
            out.push_str(&format!(
                "\\item \\texttt{{{} = {}}}\n",
                latex_escape(name),
                latex_escape(value)
            ));
        }
        out.push_str("\\end{itemize}\n");
    }
    for t in tables {
        out.push_str(&latex_table(t));
        out.push('\n');
    }
    for p in plots {
        out.push_str(&latex_plot(p));
        out.push('\n');
    }
    out.push_str("\\end{document}\n");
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
    out.push_str("  <style>text{font-family:system-ui;font-size:11px;fill:var(--plot-text,#444)}.axis{stroke:var(--plot-axis,#888);stroke-width:1}.tick{stroke:var(--plot-tick,#ccc);stroke-width:1}.line{fill:none;stroke:var(--plot-line,#2563eb);stroke-width:2}.dot{fill:var(--plot-dot,#2563eb)}</style>\n");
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

    // Axis labels (with units when present).
    let x_label = axis_label(&plot.x_axis);
    let y_label = axis_label(&plot.y_axis);
    out.push_str(&format!(
        "  <text x=\"{}\" y=\"{}\" text-anchor=\"middle\">{}</text>\n",
        pad_left + plot_w / 2.0,
        height - 8.0,
        escape(&x_label)
    ));
    out.push_str(&format!(
        "  <text x=\"16\" y=\"{}\" text-anchor=\"middle\" transform=\"rotate(-90 16 {})\">{}</text>\n",
        pad_top + plot_h / 2.0,
        pad_top + plot_h / 2.0,
        escape(&y_label)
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

    // Point markers for small series (e.g. table-backed plots).
    if plot.series.points.len() <= 30 {
        for (x, y) in &plot.series.points {
            out.push_str(&format!(
                "  <circle cx=\"{:.2}\" cy=\"{:.2}\" r=\"2.6\" class=\"dot\"/>\n",
                sx(*x),
                sy(*y)
            ));
        }
    }

    out.push_str("</svg>\n");
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use mm_ast::Column;
    use mm_plot::{Axis, PlotData, Series};
    use mm_table::HeaderGroup;
    use mm_units::Dimension;

    fn sample_table() -> EvaluatedTable {
        EvaluatedTable {
            name: Some("t".into()),
            columns: vec![
                Column {
                    name: "H".into(),
                    unit: Some(UnitExpr::linear(1.0, Dimension::length())),
                },
                Column {
                    name: "Q".into(),
                    unit: Some(UnitExpr::linear(
                        1.0,
                        Dimension::volume() / Dimension::time(),
                    )),
                },
            ],
            rows: vec![vec![
                Some(Quantity::new(
                    1.0,
                    UnitExpr::linear(1.0, Dimension::length()),
                )),
                Some(Quantity::new(
                    2.5,
                    UnitExpr::linear(1.0, Dimension::volume() / Dimension::time()),
                )),
            ]],
            header_levels: vec![vec![HeaderGroup {
                label: "Flow".into(),
                start: 0,
                end: 2,
            }]],
            spans: vec![vec![None, None]],
        }
    }

    #[test]
    fn html_and_typst_units_use_full_symbols() {
        let t = sample_table();
        assert!(table_html(&t).contains("m^3/s"));
        assert!(typst_table(&t).contains("m^3/s"));
    }

    #[test]
    fn latex_table_has_multicolumn_and_math() {
        let latex = latex_table(&sample_table());
        assert!(latex.contains("\\multicolumn{2}{c}{Flow}"));
        assert!(latex.contains("\\mathrm{m^{3}/s}"));
        assert!(latex.contains("$2.5\\ \\mathrm{m^{3}/s}$"));
    }

    #[test]
    fn latex_escapes_special_characters() {
        assert_eq!(latex_escape("a_b & 50%"), "a\\_b \\& 50\\%");
    }

    #[test]
    fn typst_plot_emits_cetz_canvas() {
        let plot = PlotData {
            series: Series {
                points: vec![(0.0, 0.0), (1.0, 2.0)],
                x_unit: UnitExpr::SCALAR,
                y_unit: UnitExpr::SCALAR,
            },
            x_axis: Axis {
                label: "x".into(),
                min: 0.0,
                max: 1.0,
                unit: UnitExpr::SCALAR,
                ticks: vec![0.0, 1.0],
            },
            y_axis: Axis {
                label: "y".into(),
                min: 0.0,
                max: 2.0,
                unit: UnitExpr::SCALAR,
                ticks: vec![0.0, 2.0],
            },
        };
        let typst = typst_plot(&plot);
        assert!(typst.contains("cetz.draw"));
        assert!(typst.contains("line("));
        let latex = latex_plot(&plot);
        assert!(latex.contains("\\begin{axis}"));
        assert!(latex.contains("\\addplot"));
    }

    #[test]
    fn affines_format_in_units() {
        let c = UnitExpr {
            scale: 1.0,
            dim: Dimension::temperature(),
            offset: 273.15,
        };
        assert_eq!(c.to_string(), "°C");
        assert_eq!(latex_unit_expr(c), "\\text{°C}");
    }
}

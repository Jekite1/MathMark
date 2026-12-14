//! Typeset expressions and quantities as styled HTML (Mathcad/Word-like).
//!
//! The output uses plain semantic spans (`m-frac`, `m-sqrt`, `m-unit`, …) so
//! the frontend can style them with CSS instead of relying on Unicode tricks.

use std::collections::HashMap;

use mm_ast::{BinOp, Expr};
use mm_units::{format_number, Dimension, Quantity, UnitExpr, DIM_COUNT};

/// Escape text for safe inclusion in HTML.
pub fn escape_html(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            _ => out.push(ch),
        }
    }
    out
}

fn unit_term(symbol: &str, exponent: f64) -> String {
    if (exponent - 1.0).abs() < 1e-9 {
        escape_html(symbol)
    } else {
        format!(
            "{}<sup>{}</sup>",
            escape_html(symbol),
            format_number(exponent).replace('-', "−")
        )
    }
}

/// Render a dimension as a unit with proper superscripts, e.g. `m³/s` or
/// `kg·m²/(s³·A²)` (styled with `<sup>` elements).
pub fn unit_html(dim: Dimension) -> String {
    const BASE: [&str; DIM_COUNT] = ["m", "kg", "s", "A", "K", "mol", "cd"];
    let mut num: Vec<String> = Vec::new();
    let mut den: Vec<String> = Vec::new();
    for i in 0..DIM_COUNT {
        let e = dim.0[i];
        if e > 0.0 {
            num.push(unit_term(BASE[i], e));
        } else if e < 0.0 {
            den.push(unit_term(BASE[i], -e));
        }
    }
    let num_s = num.join("·");
    let den_s = den.join("·");
    match (num_s.is_empty(), den_s.is_empty()) {
        (true, true) => String::new(),
        (false, true) => num_s,
        (true, false) => {
            if den.len() > 1 {
                format!("1/({den_s})")
            } else {
                format!("1/{den_s}")
            }
        }
        (false, false) => {
            if den.len() > 1 {
                format!("{num_s}/({den_s})")
            } else {
                format!("{num_s}/{den_s}")
            }
        }
    }
}

/// Render a unit expression, honoring affine symbols (°C / °F).
pub fn unit_html_expr(unit: &UnitExpr) -> String {
    if unit.is_affine() {
        escape_html(&unit.to_string())
    } else {
        unit_html(unit.dim)
    }
}

/// Render a quantity (`12.5 m/s²`) as HTML with number and upright unit.
pub fn quantity_html(q: &Quantity) -> String {
    let num = escape_html(&format_number(q.magnitude)).replace('-', "−");
    let unit = unit_html_expr(&q.unit);
    if unit.is_empty() {
        format!("<span class=\"m-val\">{num}</span>")
    } else {
        format!("<span class=\"m-val\">{num}</span> <span class=\"m-unit\">{unit}</span>")
    }
}

/// Render an expression to semantic HTML. When `substitute` is true, variables
/// are replaced by their numeric magnitudes.
pub fn render_html(expr: &Expr, vars: &HashMap<String, Quantity>, substitute: bool) -> String {
    render_node(expr, vars, substitute)
}

/// Precedence levels used to decide when parentheses are required.
fn prec(expr: &Expr) -> u8 {
    match expr {
        Expr::Binary { op, .. } => match op {
            BinOp::Add | BinOp::Sub => 1,
            BinOp::Mul | BinOp::Div => 2,
            BinOp::Pow => 4,
        },
        Expr::Neg(_) => 3,
        _ => 5,
    }
}

fn parens(inner: String) -> String {
    format!("<span class=\"m-paren\">(</span>{inner}<span class=\"m-paren\">)</span>")
}

fn render_node(expr: &Expr, vars: &HashMap<String, Quantity>, substitute: bool) -> String {
    match expr {
        Expr::Quantity { value, unit } => {
            let q = Quantity::new(*value, unit.unwrap_or(UnitExpr::SCALAR));
            quantity_html(&q)
        }
        Expr::Var(name) => {
            if substitute {
                if let Some(q) = vars.get(name) {
                    return format!(
                        "<span class=\"m-num\">{}</span>",
                        escape_html(&format_number(q.magnitude)).replace('-', "−")
                    );
                }
            }
            if name == "pi" && !substitute {
                return "<span class=\"m-const\">π</span>".to_string();
            }
            format!("<span class=\"m-var\">{}</span>", escape_html(name))
        }
        Expr::CellRef(reference) => {
            format!(
                "<span class=\"m-cellref\">{}</span>",
                escape_html(&reference.to_string())
            )
        }
        Expr::Neg(inner) => {
            let s = render_node(inner, vars, substitute);
            let s = if prec(inner) < 3 { parens(s) } else { s };
            format!("<span class=\"m-op\">−</span>{s}")
        }
        Expr::Call { name, args } => {
            if name == "sqrt" && args.len() == 1 {
                let body = render_node(&args[0], vars, substitute);
                return format!(
                    "<span class=\"m-sqrt\"><span class=\"m-radical\">√</span><span class=\"m-radicand\">{body}</span></span>"
                );
            }
            let rendered: Vec<String> = args
                .iter()
                .map(|a| render_node(a, vars, substitute))
                .collect();
            format!(
                "<span class=\"m-fn\">{}</span>({})",
                escape_html(name),
                rendered.join("<span class=\"m-op\">, </span>")
            )
        }
        Expr::Binary { op, lhs, rhs } => match op {
            BinOp::Add | BinOp::Sub => {
                let l = render_node(lhs, vars, substitute);
                let r = render_node(rhs, vars, substitute);
                let l = if prec(lhs) < 1 { parens(l) } else { l };
                let r = if prec(rhs) < 1 { parens(r) } else { r };
                let sign = if matches!(op, BinOp::Add) { "+" } else { "−" };
                format!("{l} <span class=\"m-op\">{sign}</span> {r}")
            }
            BinOp::Mul => {
                let l = render_node(lhs, vars, substitute);
                let r = render_node(rhs, vars, substitute);
                let l = if prec(lhs) <= 1 { parens(l) } else { l };
                let r = if prec(rhs) <= 1 { parens(r) } else { r };
                format!("{l} <span class=\"m-op\">·</span> {r}")
            }
            BinOp::Div => {
                let l = render_node(lhs, vars, substitute);
                let r = render_node(rhs, vars, substitute);
                let l = if prec(lhs) <= 1 { parens(l) } else { l };
                let r = if prec(rhs) <= 1 { parens(r) } else { r };
                format!(
                    "<span class=\"m-frac\"><span class=\"m-frac-num\">{l}</span><span class=\"m-frac-den\">{r}</span></span>"
                )
            }
            BinOp::Pow => {
                let base = render_node(lhs, vars, substitute);
                let base = if prec(lhs) < 5 { parens(base) } else { base };
                let exponent = render_exponent(rhs, vars, substitute);
                format!("{base}<sup class=\"m-sup\">{exponent}</sup>")
            }
        },
    }
}

fn render_exponent(expr: &Expr, vars: &HashMap<String, Quantity>, substitute: bool) -> String {
    if let Expr::Binary {
        op: BinOp::Div,
        lhs,
        rhs,
    } = expr
    {
        let l = render_node(lhs, vars, substitute);
        let r = render_node(rhs, vars, substitute);
        return format!(
            "<span class=\"m-exp-frac\"><span>{l}</span><span class=\"m-exp-bar\"></span><span>{r}</span></span>"
        );
    }
    render_node(expr, vars, substitute)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mm_units::Dimension;

    fn num(v: f64) -> Expr {
        Expr::Quantity {
            value: v,
            unit: None,
        }
    }

    #[test]
    fn formats_units_with_superscripts() {
        let vol_flow = Dimension::volume() / Dimension::time();
        assert_eq!(unit_html(vol_flow), "m<sup>3</sup>/s");
        let force =
            Dimension::mass() * Dimension::length() / (Dimension::time() * Dimension::time());
        assert_eq!(unit_html(force), "m·kg/s<sup>2</sup>");
    }

    #[test]
    fn renders_fraction_and_sqrt() {
        // (a + b) / sqrt(c)
        let expr = Expr::Binary {
            op: BinOp::Div,
            lhs: Box::new(Expr::Binary {
                op: BinOp::Add,
                lhs: Box::new(Expr::Var("a".into())),
                rhs: Box::new(Expr::Var("b".into())),
            }),
            rhs: Box::new(Expr::Call {
                name: "sqrt".into(),
                args: vec![Expr::Var("c".into())],
            }),
        };
        let html = render_html(&expr, &HashMap::new(), false);
        assert!(html.contains("m-frac"));
        assert!(html.contains("m-sqrt"));
        assert!(html.contains("m-var"));
    }

    #[test]
    fn renders_fractional_exponent() {
        let expr = Expr::Binary {
            op: BinOp::Pow,
            lhs: Box::new(Expr::Var("H".into())),
            rhs: Box::new(Expr::Binary {
                op: BinOp::Div,
                lhs: Box::new(num(3.0)),
                rhs: Box::new(num(2.0)),
            }),
        };
        let html = render_html(&expr, &HashMap::new(), false);
        assert!(html.contains("m-exp-frac"));
        assert!(html.contains("<sup"));
    }

    #[test]
    fn escapes_variable_names() {
        let html = render_html(&Expr::Var("a<b".into()), &HashMap::new(), false);
        assert!(html.contains("a&lt;b"));
    }
}

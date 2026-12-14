//! Convert expressions and quantities to LaTeX for KaTeX rendering in the UI
//! (and for LaTeX export). We rely on a battle-tested math typesetter instead
//! of hand-drawn fractions/radicals.

use std::collections::HashMap;

use mm_ast::{BinOp, Expr};
use mm_units::{format_number, Dimension, Quantity, UnitExpr, DIM_COUNT};

fn escape_text(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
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
            _ => out.push(ch),
        }
    }
    out
}

fn escape_math_name(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    for ch in s.chars() {
        match ch {
            '\\' | '{' | '}' | '$' | '&' | '#' | '^' | '_' | '%' | '~' => {
                out.push('\\');
                out.push(ch);
            }
            _ => out.push(ch),
        }
    }
    out
}

fn unit_term_latex(symbol: &str, exponent: f64) -> String {
    if (exponent - 1.0).abs() < 1e-9 {
        symbol.to_string()
    } else {
        format!("{symbol}^{{{}}}", format_number(exponent))
    }
}

/// Dimension as LaTeX math, e.g. `\mathrm{m^{3}/s}`.
pub fn unit_latex_dim(dim: Dimension) -> String {
    const BASE: [&str; DIM_COUNT] = ["m", "kg", "s", "A", "K", "mol", "cd"];
    let mut num: Vec<String> = Vec::new();
    let mut den: Vec<String> = Vec::new();
    for i in 0..DIM_COUNT {
        let e = dim.0[i];
        if e > 0.0 {
            num.push(unit_term_latex(BASE[i], e));
        } else if e < 0.0 {
            den.push(unit_term_latex(BASE[i], -e));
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

/// Unit expression as LaTeX, honoring affine symbols (°C / °F) and named
/// derived units (kJ, kW, kPa, V, Ohm, …).
pub fn unit_latex_expr(unit: &UnitExpr) -> String {
    if unit.is_affine() {
        return format!("\\text{{{}}}", escape_text(&unit.to_string()));
    }
    if let Some(sym) = mm_units::unit_symbol(unit.dim, unit.scale, unit.offset) {
        return format!("\\mathrm{{{}}}", escape_text(sym));
    }
    unit_latex_dim(unit.dim)
}

/// Render a quantity as LaTeX math (`12.5\ \mathrm{m/s^{2}}`).
pub fn quantity_latex(q: &Quantity) -> String {
    let num = format_number(q.magnitude);
    if q.unit.is_scalar() {
        num
    } else {
        format!("{num}\\ {}", unit_latex_expr(&q.unit))
    }
}

/// Render an expression as LaTeX math (without surrounding `$`). When
/// `substitute` is true, variables are replaced by their numeric magnitudes.
pub fn render_latex(expr: &Expr, vars: &HashMap<String, Quantity>, substitute: bool) -> String {
    match expr {
        Expr::Quantity { value, unit } => {
            let q = Quantity::new(*value, unit.unwrap_or(UnitExpr::SCALAR));
            quantity_latex(&q)
        }
        Expr::Var(name) => {
            if substitute {
                if let Some(q) = vars.get(name) {
                    return format_number(q.magnitude);
                }
            }
            if name == "pi" && !substitute {
                return "\\pi".to_string();
            }
            format!("\\mathit{{{}}}", escape_math_name(name))
        }
        Expr::CellRef(reference) => {
            let name = reference.to_string();
            if substitute {
                if let Some(q) = vars.get(&name) {
                    return format_number(q.magnitude);
                }
            }
            format!("\\text{{{}}}", escape_text(&name))
        }
        Expr::Neg(inner) => {
            let child = render_latex(inner, vars, substitute);
            let child = if matches!(inner.as_ref(), Expr::Binary { .. } | Expr::Neg(_)) {
                format!("\\left({child}\\right)")
            } else {
                child
            };
            format!("-{child}")
        }
        Expr::Call { name, args } => {
            let rendered: Vec<String> = args
                .iter()
                .map(|a| render_latex(a, vars, substitute))
                .collect();
            match name.as_str() {
                "sqrt" if rendered.len() == 1 => format!("\\sqrt{{{}}}", rendered[0]),
                "abs" if rendered.len() == 1 => {
                    format!("\\left|{}\\right|", rendered[0])
                }
                "sin" | "cos" | "tan" | "exp" | "ln" | "log" => {
                    format!("\\{name}\\left({}\\right)", rendered.join(", "))
                }
                _ => format!(
                    "\\operatorname{{{}}}\\left({}\\right)",
                    escape_math_name(name),
                    rendered.join(", ")
                ),
            }
        }
        Expr::Binary { op, lhs, rhs } => match op {
            BinOp::Add | BinOp::Sub => {
                let l = render_latex(lhs, vars, substitute);
                let r = render_latex(rhs, vars, substitute);
                let r = if matches!(
                    rhs.as_ref(),
                    Expr::Binary {
                        op: BinOp::Add | BinOp::Sub,
                        ..
                    }
                ) {
                    format!("\\left({r}\\right)")
                } else {
                    r
                };
                let sign = if matches!(op, BinOp::Add) { "+" } else { "-" };
                format!("{l} {sign} {r}")
            }
            BinOp::Mul => {
                let l = render_latex(lhs, vars, substitute);
                let r = render_latex(rhs, vars, substitute);
                let wrap = |e: &Expr, s: String| {
                    if matches!(
                        e,
                        Expr::Binary {
                            op: BinOp::Add | BinOp::Sub,
                            ..
                        }
                    ) {
                        format!("\\left({s}\\right)")
                    } else {
                        s
                    }
                };
                format!("{}\\cdot {}", wrap(lhs, l), wrap(rhs, r))
            }
            BinOp::Div => {
                let l = render_latex(lhs, vars, substitute);
                let r = render_latex(rhs, vars, substitute);
                format!("\\dfrac{{{l}}}{{{r}}}")
            }
            BinOp::Pow => {
                let base = render_latex(lhs, vars, substitute);
                let base = if matches!(lhs.as_ref(), Expr::Binary { .. } | Expr::Neg(_)) {
                    format!("\\left({base}\\right)")
                } else {
                    base
                };
                let exp = render_latex(rhs, vars, substitute);
                format!("{base}^{{{exp}}}")
            }
        },
    }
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
    fn formats_units_in_latex() {
        let vol_flow = Dimension::volume() / Dimension::time();
        assert_eq!(unit_latex_dim(vol_flow), "\\mathrm{m^{3}/s}");
    }

    #[test]
    fn renders_fraction_and_sqrt() {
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
        let tex = render_latex(&expr, &HashMap::new(), false);
        assert!(tex.contains("\\dfrac"));
        assert!(tex.contains("\\sqrt{\\mathit{c}}"));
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
        let tex = render_latex(&expr, &HashMap::new(), false);
        assert!(
            tex.contains("\\mathit{H}^{{\\dfrac{3}{2}}}")
                || tex.contains("\\mathit{H}^{\\dfrac{3}{2}}")
        );
    }

    #[test]
    fn renders_units_inside_quantities() {
        let expr = Expr::Quantity {
            value: 12.5,
            unit: Some(UnitExpr::linear(1.0, Dimension::length())),
        };
        let tex = render_latex(&expr, &HashMap::new(), false);
        assert_eq!(tex, "12.5\\ \\mathrm{m}");
    }

    #[test]
    fn renders_affine_units_as_text() {
        let c = UnitExpr {
            scale: 1.0,
            dim: Dimension::temperature(),
            offset: 273.15,
        };
        let q = Quantity::new(20.0, c);
        assert_eq!(quantity_latex(&q), "20\\ \\text{°C}");
    }
}

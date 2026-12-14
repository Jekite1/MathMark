//! Plot engine: sample a series over a range and compute axis metadata. The
//! result is the single source of truth for SVG and Typst export.

use mm_ast::{Definition, Expr, PlotSeries, PlotSpec};
use mm_eval::{EvalError, Evaluator};
use mm_table::EvaluatedTable;
use mm_units::{Quantity, UnitExpr};

const DEFAULT_SAMPLES: usize = 101;

/// A computed plot ready for rendering.
#[derive(Debug, Clone, PartialEq)]
pub struct PlotData {
    pub series: Series,
    pub x_axis: Axis,
    pub y_axis: Axis,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Series {
    pub points: Vec<(f64, f64)>,
    pub x_unit: UnitExpr,
    pub y_unit: UnitExpr,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Axis {
    pub label: String,
    pub min: f64,
    pub max: f64,
    pub unit: UnitExpr,
    pub ticks: Vec<f64>,
}

/// Sample a plot specification into points and axis metadata. Expression
/// series are sampled over their range; table series read columns from the
/// already evaluated tables.
pub fn sample(
    spec: &PlotSpec,
    definitions: &[Definition],
    vars: &Evaluator,
    tables: &[EvaluatedTable],
) -> Result<PlotData, EvalError> {
    match &spec.series {
        PlotSeries::Table { table, x, y } => sample_table(table, x, y, tables),
        PlotSeries::Expr(expr) => sample_expr(expr, spec, definitions, vars),
    }
}

fn sample_expr(
    series: &Expr,
    spec: &PlotSpec,
    definitions: &[Definition],
    vars: &Evaluator,
) -> Result<PlotData, EvalError> {
    let (series_expr, y_label) = resolve_series(series, &spec.independent, definitions);
    let x_unit = spec.unit.unwrap_or(UnitExpr::SCALAR);
    let (start, end) = spec.range;
    let n = DEFAULT_SAMPLES;

    let mut xs = Vec::with_capacity(n);
    let mut ys = Vec::with_capacity(n);
    let mut y_unit = None;

    for i in 0..n {
        let t = if n > 1 {
            i as f64 / (n - 1) as f64
        } else {
            0.0
        };
        let x_val = start + (end - start) * t;
        let y = vars.eval_override(
            &series_expr,
            &spec.independent,
            Quantity::new(x_val, x_unit),
        )?;
        if y_unit.is_none() {
            y_unit = Some(y.unit);
        }
        xs.push(x_val);
        ys.push(y.magnitude);
    }

    let y_unit = y_unit.unwrap_or(UnitExpr::SCALAR);
    let x_axis = build_axis(&spec.independent, &xs, x_unit);
    let y_axis = build_axis(&y_label, &ys, y_unit);
    Ok(PlotData {
        series: Series {
            points: xs.into_iter().zip(ys).collect(),
            x_unit,
            y_unit,
        },
        x_axis,
        y_axis,
    })
}

fn sample_table(
    table: &str,
    x: &str,
    y: &str,
    tables: &[EvaluatedTable],
) -> Result<PlotData, EvalError> {
    let t = tables
        .iter()
        .find(|t| t.name.as_deref() == Some(table))
        .ok_or_else(|| EvalError::Plot(format!("unknown table '{table}'")))?;
    let xi = t
        .columns
        .iter()
        .position(|c| c.name == x)
        .ok_or_else(|| EvalError::Plot(format!("table '{table}' has no column '{x}'")))?;
    let yi = t
        .columns
        .iter()
        .position(|c| c.name == y)
        .ok_or_else(|| EvalError::Plot(format!("table '{table}' has no column '{y}'")))?;
    let mut xs = Vec::with_capacity(t.rows.len());
    let mut ys = Vec::with_capacity(t.rows.len());
    let mut x_unit = None;
    let mut y_unit = None;
    for row in &t.rows {
        if let (Some(qx), Some(qy)) = (
            row.get(xi).copied().flatten(),
            row.get(yi).copied().flatten(),
        ) {
            if x_unit.is_none() {
                x_unit = Some(qx.unit);
            }
            if y_unit.is_none() {
                y_unit = Some(qy.unit);
            }
            xs.push(qx.magnitude);
            ys.push(qy.magnitude);
        }
    }
    if xs.is_empty() {
        return Err(EvalError::Plot(format!(
            "table '{table}' has no data for '{x}' vs '{y}'"
        )));
    }
    let x_unit = x_unit.unwrap_or(UnitExpr::SCALAR);
    let y_unit = y_unit.unwrap_or(UnitExpr::SCALAR);
    let x_axis = build_axis(x, &xs, x_unit);
    let y_axis = build_axis(y, &ys, y_unit);
    Ok(PlotData {
        series: Series {
            points: xs.into_iter().zip(ys).collect(),
            x_unit,
            y_unit,
        },
        x_axis,
        y_axis,
    })
}

/// Resolve `name(var)` sugar into `name`'s formula when `var` is the
/// independent variable; also return the y-axis label.
fn resolve_series(series: &Expr, independent: &str, definitions: &[Definition]) -> (Expr, String) {
    if let Expr::Call { name, args } = series {
        if args.len() == 1 {
            if let Expr::Var(arg) = &args[0] {
                if arg == independent {
                    if let Some(def) = definitions.iter().find(|d| &d.name == name) {
                        return (def.value.clone(), name.clone());
                    }
                }
            }
        }
    }
    (series.clone(), "y".to_string())
}

fn build_axis(label: &str, values: &[f64], unit: UnitExpr) -> Axis {
    let min = values.iter().copied().fold(f64::INFINITY, f64::min);
    let max = values.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    Axis {
        label: label.to_string(),
        min,
        max,
        unit,
        ticks: nice_ticks(min, max),
    }
}

/// "Nice" evenly spaced ticks across `[min, max]`.
fn nice_ticks(min: f64, max: f64) -> Vec<f64> {
    if !min.is_finite() || !max.is_finite() || min >= max {
        return Vec::new();
    }
    let step = nice_step((max - min) / 5.0);
    let start = (min / step).ceil() * step;
    let mut ticks = Vec::new();
    let mut t = start;
    while t <= max + step * 1e-9 {
        ticks.push(t);
        t += step;
    }
    ticks
}

fn nice_step(raw: f64) -> f64 {
    if raw <= 0.0 {
        return 1.0;
    }
    let mag = 10f64.powf(raw.log10().floor());
    let norm = raw / mag;
    let nice = if norm <= 1.0 {
        1.0
    } else if norm <= 2.0 {
        2.0
    } else if norm <= 5.0 {
        5.0
    } else {
        10.0
    };
    nice * mag
}

#[cfg(test)]
mod tests {
    use super::*;
    use mm_ast::{BinOp, Expr};

    fn scalar(v: f64) -> Expr {
        Expr::Quantity {
            value: v,
            unit: None,
        }
    }

    #[test]
    fn samples_a_linear_series() {
        let spec = PlotSpec {
            series: PlotSeries::Expr(Expr::Binary {
                op: BinOp::Mul,
                lhs: Box::new(scalar(2.0)),
                rhs: Box::new(Expr::Var("x".into())),
            }),
            independent: "x".into(),
            range: (0.0, 2.0),
            unit: None,
        };
        let ev = Evaluator::new();
        let data = sample(&spec, &[], &ev, &[]).unwrap();
        let pts = &data.series.points;
        assert_eq!(pts.len(), 101);
        assert!((pts[0].1).abs() < 1e-9);
        assert!((pts[100].0 - 2.0).abs() < 1e-9);
        assert!((pts[100].1 - 4.0).abs() < 1e-9);
        assert!(data.x_axis.ticks.len() >= 3);
    }

    #[test]
    fn samples_columns_from_a_named_table() {
        use mm_ast::Column;
        use mm_units::Dimension;

        let spec = PlotSpec {
            series: PlotSeries::Table {
                table: "t".into(),
                x: "H".into(),
                y: "Q".into(),
            },
            independent: "x".into(),
            range: (0.0, 0.0),
            unit: None,
        };
        let table = EvaluatedTable {
            name: Some("t".into()),
            columns: vec![
                Column {
                    name: "H".into(),
                    unit: Some(UnitExpr::linear(1.0, Dimension::length())),
                },
                Column {
                    name: "Q".into(),
                    unit: None,
                },
            ],
            rows: vec![
                vec![
                    Some(Quantity::new(
                        1.0,
                        UnitExpr::linear(1.0, Dimension::length()),
                    )),
                    Some(Quantity::scalar(10.0)),
                ],
                vec![
                    Some(Quantity::new(
                        2.0,
                        UnitExpr::linear(1.0, Dimension::length()),
                    )),
                    Some(Quantity::scalar(20.0)),
                ],
            ],
            header_levels: vec![],
            spans: vec![vec![None, None], vec![None, None]],
        };
        let ev = Evaluator::new();
        let data = sample(&spec, &[], &ev, &[table]).unwrap();
        assert_eq!(data.series.points, vec![(1.0, 10.0), (2.0, 20.0)]);
        assert_eq!(data.x_axis.label, "H");
        assert_eq!(data.y_axis.label, "Q");
    }
}

//! Unit-aware table engine with `@col` (row-relative) and `A2` (absolute)
//! cell references.

use std::collections::HashMap;

use mm_ast::{Cell, Column, ColumnRef, ColumnTree, GeneratedColumn, GeneratedTable, Table};
use mm_eval::{EvalError, Evaluator};
use mm_units::{Quantity, UnitExpr};

/// Source span of an editable table cell (byte offsets into the document).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct CellSpan {
    pub start: u32,
    pub end: u32,
    pub formula: bool,
}

/// A table with every cell evaluated to a quantity (or empty).
#[derive(Debug, Clone, PartialEq)]
pub struct EvaluatedTable {
    /// Optional name of a generated table (`@table(name, ...)`).
    pub name: Option<String>,
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Option<Quantity>>>,
    /// Multi-level header: per level, group labels with their leaf column span.
    pub header_levels: Vec<Vec<HeaderGroup>>,
    /// Per-cell source spans (literals and formulas).
    pub spans: Vec<Vec<Option<CellSpan>>>,
}

/// A group label spanning leaf columns `[start, end)` at one header level.
#[derive(Debug, Clone, PartialEq)]
pub struct HeaderGroup {
    pub label: String,
    pub start: usize,
    pub end: usize,
}

/// Evaluate all cells of a table, top-to-bottom and left-to-right.
///
/// `@col` resolves within the current row; `A2` resolves by absolute position
/// (column letters and a 1-based row number where row 1 is the header). Cells
/// are computed in order, so a formula may reference earlier columns in the
/// same row and any cell in earlier rows.
pub fn evaluate(table: &Table, ev: &Evaluator) -> Result<EvaluatedTable, EvalError> {
    let mut col_by_name = HashMap::new();
    for (i, col) in table.columns.iter().enumerate() {
        col_by_name.insert(col.name.clone(), i);
    }

    let mut grid: Vec<Vec<Option<Quantity>>> = Vec::with_capacity(table.rows.len());
    let mut spans: Vec<Vec<Option<CellSpan>>> = Vec::with_capacity(table.rows.len());
    for (row_i, cells) in table.rows.iter().enumerate() {
        let mut row_vals = vec![None; table.columns.len()];
        let mut row_spans = vec![None; table.columns.len()];
        for (col_j, cell) in cells.iter().enumerate() {
            let value = match cell {
                Cell::Empty => None,
                Cell::Literal { value, span } => {
                    row_spans[col_j] = Some(CellSpan {
                        start: span.start,
                        end: span.end,
                        formula: false,
                    });
                    Some(apply_column_unit(*value, &table.columns[col_j]))
                }
                Cell::Formula { expr, span } => {
                    row_spans[col_j] = Some(CellSpan {
                        start: span.start,
                        end: span.end,
                        formula: true,
                    });
                    let resolver = |reference: &ColumnRef| {
                        resolve(reference, &grid, &row_vals, row_i, &col_by_name)
                    };
                    let q = ev.eval_with(expr, &resolver)?;
                    // Enforce the column's declared unit (dimension check).
                    let q = match table.columns[col_j].unit {
                        Some(unit) => q.convert_to(unit).map_err(EvalError::Unit)?,
                        None => q,
                    };
                    Some(q)
                }
            };
            row_vals[col_j] = value;
        }
        grid.push(row_vals);
        spans.push(row_spans);
    }

    Ok(EvaluatedTable {
        name: None,
        columns: table.columns.clone(),
        rows: grid,
        header_levels: Vec::new(),
        spans,
    })
}

/// Evaluate a generated table: sample `independent` across `range` and compute
/// every column formula per step.
pub fn evaluate_generated(
    table: &GeneratedTable,
    vars: &Evaluator,
) -> Result<EvaluatedTable, EvalError> {
    let (leaves, header_levels) = flatten(&table.columns);
    let unit = table.unit.unwrap_or(UnitExpr::SCALAR);
    let (start, end) = table.range;
    let step = table.step.unwrap_or((end - start) / 10.0);
    let n = ((end - start) / step).round() as usize + 1;

    // The independent sweep variable is always the first column so tables are
    // self-describing and can feed `@plot(table(name), x = ..., y = ...)`.
    let mut columns: Vec<Column> = vec![Column {
        name: table.independent.clone(),
        unit: table.unit,
    }];
    columns.extend(leaves.iter().map(|c| Column {
        name: c.name.clone(),
        unit: c.target_unit,
    }));
    let header_levels: Vec<Vec<HeaderGroup>> = header_levels
        .into_iter()
        .map(|level| {
            level
                .into_iter()
                .map(|g| HeaderGroup {
                    label: g.label,
                    start: g.start + 1,
                    end: g.end + 1,
                })
                .collect()
        })
        .collect();

    let mut rows = Vec::with_capacity(n);
    for i in 0..n {
        let x = start + i as f64 * step;
        let x_q = Quantity::new(x, unit);
        let mut row = Vec::with_capacity(leaves.len() + 1);
        row.push(Some(x_q));
        for col in &leaves {
            let q = vars.eval_override(&col.formula, &table.independent, x_q)?;
            let q = match col.target_unit {
                Some(target) => q.convert_to(target).map_err(EvalError::Unit)?,
                None => q,
            };
            row.push(Some(q));
        }
        rows.push(row);
    }

    let width = leaves.len() + 1;
    Ok(EvaluatedTable {
        name: table.name.clone(),
        columns,
        rows,
        header_levels,
        spans: vec![vec![None; width]; n],
    })
}

/// Flatten a column tree into leaf columns (in order) and per-level header
/// groups with their leaf spans.
fn flatten(tree: &[ColumnTree]) -> (Vec<GeneratedColumn>, Vec<Vec<HeaderGroup>>) {
    let mut leaves = Vec::new();
    let mut levels: Vec<Vec<HeaderGroup>> = Vec::new();

    fn walk(
        nodes: &[ColumnTree],
        depth: usize,
        levels: &mut Vec<Vec<HeaderGroup>>,
        leaves: &mut Vec<GeneratedColumn>,
    ) {
        for node in nodes {
            match node {
                ColumnTree::Leaf(col) => leaves.push(col.clone()),
                ColumnTree::Group { label, children } => {
                    if levels.len() <= depth {
                        levels.resize(depth + 1, Vec::new());
                    }
                    let start = leaves.len();
                    walk(children, depth + 1, levels, leaves);
                    let end = leaves.len();
                    levels[depth].push(HeaderGroup {
                        label: label.clone(),
                        start,
                        end,
                    });
                }
            }
        }
    }

    walk(tree, 0, &mut levels, &mut leaves);
    (leaves, levels)
}

fn apply_column_unit(value: f64, column: &Column) -> Quantity {
    match column.unit {
        Some(unit) => Quantity::new(value, unit),
        None => Quantity::scalar(value),
    }
}

fn resolve(
    reference: &ColumnRef,
    grid: &[Vec<Option<Quantity>>],
    row_vals: &[Option<Quantity>],
    row_i: usize,
    col_by_name: &HashMap<String, usize>,
) -> Option<Quantity> {
    match reference {
        ColumnRef::Current { col } => {
            let idx = *col_by_name.get(col)?;
            row_vals.get(idx).copied().flatten()
        }
        ColumnRef::Absolute { col, row } => {
            let col_idx = col_index(col);
            let data_row = (*row as usize).checked_sub(2)?;
            if data_row == row_i {
                row_vals.get(col_idx).copied().flatten()
            } else {
                grid.get(data_row)?.get(col_idx).copied().flatten()
            }
        }
    }
}

/// Convert spreadsheet column letters to a 0-based index (A -> 0, B -> 1, ...).
fn col_index(letters: &str) -> usize {
    letters
        .bytes()
        .map(|b| b.to_ascii_uppercase())
        .fold(0usize, |acc, b| acc * 26 + (b - b'A' + 1) as usize)
        .saturating_sub(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use mm_ast::{
        BinOp, Cell, Column, ColumnRef, ColumnTree, Expr, GeneratedColumn, GeneratedTable, Table,
    };
    use mm_units::{Dimension, UnitExpr};
    use mm_util::{SourceId, Span};

    fn dummy_span() -> Span {
        Span::new(SourceId(0), 0, 0)
    }

    fn length() -> Option<UnitExpr> {
        Some(UnitExpr {
            scale: 1.0,
            dim: Dimension::length(),
            offset: 0.0,
        })
    }

    fn scalar(v: f64) -> Expr {
        Expr::Quantity {
            value: v,
            unit: None,
        }
    }

    #[test]
    fn col_index_is_zero_based() {
        assert_eq!(col_index("A"), 0);
        assert_eq!(col_index("B"), 1);
        assert_eq!(col_index("Z"), 25);
        assert_eq!(col_index("AA"), 26);
    }

    #[test]
    fn evaluates_generated_table_sweep() {
        let table = GeneratedTable {
            name: None,
            independent: "x".into(),
            range: (0.0, 1.0),
            step: Some(0.5),
            unit: None,
            columns: vec![ColumnTree::Leaf(GeneratedColumn {
                name: "sq".into(),
                formula: Expr::Binary {
                    op: BinOp::Pow,
                    lhs: Box::new(Expr::Var("x".into())),
                    rhs: Box::new(scalar(2.0)),
                },
                target_unit: None,
            })],
        };
        let ev = Evaluator::new();
        let result = evaluate_generated(&table, &ev).unwrap();
        assert_eq!(result.rows.len(), 3); // x = 0, 0.5, 1
        assert_eq!(result.columns[0].name, "x");
        assert_eq!(result.rows[0][0].unwrap().magnitude, 0.0);
        assert_eq!(result.rows[1][0].unwrap().magnitude, 0.5);
        assert_eq!(result.rows[2][0].unwrap().magnitude, 1.0);
        assert_eq!(result.rows[0][1].unwrap().magnitude, 0.0);
        assert_eq!(result.rows[1][1].unwrap().magnitude, 0.25);
        assert_eq!(result.rows[2][1].unwrap().magnitude, 1.0);
    }

    #[test]
    fn formula_with_wrong_dimension_is_rejected() {
        // Column Q is declared [m^3/s], but the formula yields a length (m).
        let table = Table {
            columns: vec![
                Column {
                    name: "H".into(),
                    unit: length(),
                },
                Column {
                    name: "Q".into(),
                    unit: Some(UnitExpr {
                        scale: 1.0,
                        dim: Dimension::volume() / Dimension::time(),
                        offset: 0.0,
                    }),
                },
            ],
            rows: vec![vec![
                Cell::Literal {
                    value: 2.0,
                    span: dummy_span(),
                },
                Cell::Formula {
                    expr: Expr::CellRef(ColumnRef::Current { col: "H".into() }),
                    span: dummy_span(),
                },
            ]],
            style: Default::default(),
            span: dummy_span(),
        };
        let ev = Evaluator::new();
        assert!(evaluate(&table, &ev).is_err());
    }

    #[test]
    fn evaluates_row_relative_and_absolute_refs() {
        let table = Table {
            columns: vec![
                Column {
                    name: "H".into(),
                    unit: length(),
                },
                Column {
                    name: "Q".into(),
                    unit: None,
                },
                Column {
                    name: "v".into(),
                    unit: None,
                },
            ],
            rows: vec![vec![
                Cell::Literal {
                    value: 2.0,
                    span: dummy_span(),
                },
                Cell::Formula {
                    expr: Expr::Binary {
                        op: BinOp::Pow,
                        lhs: Box::new(Expr::CellRef(ColumnRef::Current { col: "H".into() })),
                        rhs: Box::new(scalar(2.0)),
                    },
                    span: dummy_span(),
                },
                Cell::Formula {
                    expr: Expr::Binary {
                        op: BinOp::Mul,
                        lhs: Box::new(Expr::CellRef(ColumnRef::Absolute {
                            col: "A".into(),
                            row: 2,
                        })),
                        rhs: Box::new(scalar(2.0)),
                    },
                    span: dummy_span(),
                },
            ]],
            style: Default::default(),
            span: dummy_span(),
        };
        let ev = Evaluator::new();
        let result = evaluate(&table, &ev).unwrap();
        let row = &result.rows[0];
        assert_eq!(row[0].unwrap().magnitude, 2.0);
        assert_eq!(row[1].unwrap().magnitude, 4.0); // @H^2
        assert_eq!(row[2].unwrap().magnitude, 4.0); // A2 * 2
    }
}

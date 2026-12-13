//! Unit-aware table engine with `@col` (row-relative) and `A2` (absolute)
//! cell references.

use std::collections::HashMap;

use mm_ast::{Cell, Column, ColumnRef, Table};
use mm_eval::{EvalError, Evaluator};
use mm_units::Quantity;

/// A table with every cell evaluated to a quantity (or empty).
#[derive(Debug, Clone, PartialEq)]
pub struct EvaluatedTable {
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Option<Quantity>>>,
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
    for (row_i, cells) in table.rows.iter().enumerate() {
        let mut row_vals = vec![None; table.columns.len()];
        for (col_j, cell) in cells.iter().enumerate() {
            let value = match cell {
                Cell::Empty => None,
                Cell::Literal(v) => Some(apply_column_unit(*v, &table.columns[col_j])),
                Cell::Formula(expr) => {
                    let resolver = |reference: &ColumnRef| {
                        resolve(reference, &grid, &row_vals, row_i, &col_by_name)
                    };
                    Some(ev.eval_with(expr, &resolver)?)
                }
            };
            row_vals[col_j] = value;
        }
        grid.push(row_vals);
    }

    Ok(EvaluatedTable {
        columns: table.columns.clone(),
        rows: grid,
    })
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
    use mm_ast::{BinOp, Cell, Column, ColumnRef, Expr, Table};
    use mm_units::{Dimension, UnitExpr};

    fn length() -> Option<UnitExpr> {
        Some(UnitExpr {
            scale: 1.0,
            dim: Dimension::length(),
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
                Cell::Literal(2.0),
                Cell::Formula(Expr::Binary {
                    op: BinOp::Pow,
                    lhs: Box::new(Expr::CellRef(ColumnRef::Current { col: "H".into() })),
                    rhs: Box::new(scalar(2.0)),
                }),
                Cell::Formula(Expr::Binary {
                    op: BinOp::Mul,
                    lhs: Box::new(Expr::CellRef(ColumnRef::Absolute {
                        col: "A".into(),
                        row: 2,
                    })),
                    rhs: Box::new(scalar(2.0)),
                }),
            ]],
        };
        let ev = Evaluator::new();
        let result = evaluate(&table, &ev).unwrap();
        let row = &result.rows[0];
        assert_eq!(row[0].unwrap().magnitude, 2.0);
        assert_eq!(row[1].unwrap().magnitude, 4.0); // @H^2
        assert_eq!(row[2].unwrap().magnitude, 4.0); // A2 * 2
    }
}

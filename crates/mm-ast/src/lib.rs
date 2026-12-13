//! Syntax tree types for the document and formula language.
//!
//! Iteration 1 covers scalar definitions. Tables and plots arrive in later
//! iterations and will extend [`Document`] with ordered blocks.

use mm_units::UnitExpr;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// A numeric literal with an optional attached unit.
    Quantity { value: f64, unit: Option<UnitExpr> },
    /// A reference to a document variable.
    Var(String),
    /// A function call such as `sqrt(2*g)`.
    Call { name: String, args: Vec<Expr> },
    /// A binary operation.
    Binary {
        op: BinOp,
        lhs: Box<Expr>,
        rhs: Box<Expr>,
    },
    /// Unary minus.
    Neg(Box<Expr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

/// A variable definition: `name = value` with an optional target unit.
#[derive(Debug, Clone, PartialEq)]
pub struct Definition {
    pub name: String,
    pub value: Expr,
    pub target_unit: Option<UnitExpr>,
}

/// The document for Iteration 1: definitions in source order.
///
/// Headings, prose, tables and plots are recognized (and skipped) by the parser
/// but not yet materialized here.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Document {
    pub definitions: Vec<Definition>,
}

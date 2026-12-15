//! Syntax tree types for the document and formula language.
//!
//! Iteration 2 adds tables with row-relative (`@H`) and absolute (`A2`) cell
//! references.

use std::fmt;

use mm_units::UnitExpr;
use mm_util::Span;

#[derive(Debug, Clone, PartialEq)]
pub enum Expr {
    /// A numeric literal with an optional attached unit.
    Quantity { value: f64, unit: Option<UnitExpr> },
    /// A reference to a document variable.
    Var(String),
    /// A reference to a table cell.
    CellRef(ColumnRef),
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

/// A reference into a table: row-relative by column name (`@H`) or absolute by
/// column letters and a 1-based row number (`A2`, where row 1 is the header).
#[derive(Debug, Clone, PartialEq)]
pub enum ColumnRef {
    Current { col: String },
    Absolute { col: String, row: u32 },
}

impl fmt::Display for ColumnRef {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ColumnRef::Current { col } => write!(f, "@{col}"),
            ColumnRef::Absolute { col, row } => write!(f, "{col}{row}"),
        }
    }
}

/// A variable definition: `name = value` with an optional target unit.
#[derive(Debug, Clone, PartialEq)]
pub struct Definition {
    pub name: String,
    pub value: Expr,
    pub target_unit: Option<UnitExpr>,
    /// Byte span of the definition in its source.
    pub span: Span,
}

/// Text alignment for headings and paragraphs.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Align {
    #[default]
    Left,
    Center,
    Right,
    Justify,
}

impl Align {
    /// Parse an alignment keyword; returns `None` for unknown values.
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "left" => Some(Self::Left),
            "center" | "centre" => Some(Self::Center),
            "right" => Some(Self::Right),
            "justify" => Some(Self::Justify),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Left => "left",
            Self::Center => "center",
            Self::Right => "right",
            Self::Justify => "justify",
        }
    }
}

/// How a table sizes itself horizontally.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum TableLayout {
    /// Shrink to fit the content and centre/align inside the sheet.
    #[default]
    Hug,
    /// Fill the available width, distributing extra space across columns.
    Fill,
    /// Fill the available width with equal, fixed column widths.
    Fixed,
}

impl TableLayout {
    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "hug" | "auto" => Some(Self::Hug),
            "fill" => Some(Self::Fill),
            "fixed" => Some(Self::Fixed),
            _ => None,
        }
    }

    pub fn as_str(self) -> &'static str {
        match self {
            Self::Hug => "hug",
            Self::Fill => "fill",
            Self::Fixed => "fixed",
        }
    }
}

/// Presentation hints for a table, written as a comment directive above it:
/// `<!-- @table layout=hug align=center -->`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct TableStyle {
    pub layout: TableLayout,
    pub align: Align,
}

/// A markdown table: columns with optional units and data rows of cells.
#[derive(Debug, Clone, PartialEq)]
pub struct Table {
    pub columns: Vec<Column>,
    pub rows: Vec<Vec<Cell>>,
    pub style: TableStyle,
    /// Byte span covering the table's source lines.
    pub span: Span,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Column {
    pub name: String,
    pub unit: Option<UnitExpr>,
}

#[derive(Debug, Clone, PartialEq)]
pub enum Cell {
    Empty,
    Literal { value: f64, span: Span },
    Formula { expr: Expr, span: Span },
}

/// Where a plot gets its data from.
#[derive(Debug, Clone, PartialEq)]
pub enum PlotSeries {
    /// An expression sampled over a range (`@plot(Q(H), H = 0..3 m)`).
    Expr(Expr),
    /// Columns of a named evaluated table (`@plot(table(q_h), x = H, y = Q)`).
    Table { table: String, x: String, y: String },
}

/// A plot directive: `@plot(series, var = start..end [unit])` or
/// `@plot(table(name), x = col, y = col)`.
#[derive(Debug, Clone, PartialEq)]
pub struct PlotSpec {
    /// The expression or table-backed series.
    pub series: PlotSeries,
    /// The independent variable name.
    pub independent: String,
    /// The sampling range (start, end) in the independent variable's units.
    pub range: (f64, f64),
    /// Unit of the independent variable.
    pub unit: Option<UnitExpr>,
}

/// A generated table: `@table(name, var = start..end [step step] [unit]) { ... }`.
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedTable {
    pub name: Option<String>,
    pub independent: String,
    pub range: (f64, f64),
    pub step: Option<f64>,
    pub unit: Option<UnitExpr>,
    pub columns: Vec<ColumnTree>,
}

/// A column tree: leaf columns and nested groups (multi-level headers).
#[derive(Debug, Clone, PartialEq)]
pub enum ColumnTree {
    Group {
        label: String,
        children: Vec<ColumnTree>,
    },
    Leaf(GeneratedColumn),
}

#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedColumn {
    pub name: String,
    pub formula: Expr,
    pub target_unit: Option<UnitExpr>,
}

/// A block in a document, in source order.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading {
        level: u8,
        text: String,
        span: Span,
        align: Align,
    },
    Paragraph {
        text: String,
        span: Span,
        align: Align,
    },
    Definition(Definition),
    Table(Table),
    GeneratedTable(GeneratedTable),
    Plot(PlotSpec),
}

/// The document: an ordered sequence of blocks.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Document {
    pub blocks: Vec<Block>,
}

impl Document {
    pub fn definitions(&self) -> impl Iterator<Item = &Definition> {
        self.blocks.iter().filter_map(|b| match b {
            Block::Definition(d) => Some(d),
            _ => None,
        })
    }

    pub fn tables(&self) -> impl Iterator<Item = &Table> {
        self.blocks.iter().filter_map(|b| match b {
            Block::Table(t) => Some(t),
            _ => None,
        })
    }

    pub fn generated_tables(&self) -> impl Iterator<Item = &GeneratedTable> {
        self.blocks.iter().filter_map(|b| match b {
            Block::GeneratedTable(t) => Some(t),
            _ => None,
        })
    }

    pub fn plots(&self) -> impl Iterator<Item = &PlotSpec> {
        self.blocks.iter().filter_map(|b| match b {
            Block::Plot(p) => Some(p),
            _ => None,
        })
    }
}

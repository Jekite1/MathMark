//! Document and formula parser producing the AST.
//!
//! Iteration 2 parses inline `` `name = expr` `` definitions and Markdown tables
//! (with `@col` and `A2` cell references). Headings, prose, fenced blocks and
//! `@plot`/`@table` directives are recognized and skipped for now.

use mm_ast::{
    Align, BinOp, Block, Cell, Column, ColumnRef, ColumnTree, Definition, Document, Expr,
    GeneratedColumn, GeneratedTable, PlotSeries, PlotSpec, Table, TableLayout, TableStyle,
};
use mm_lexer::{lex, Token, TokenKind};
use mm_units::{UnitExpr, UnitRegistry};
use mm_util::{SourceId, Span};

/// A parse failure with a message and a byte span into the source.
#[derive(Debug, Clone)]
pub struct ParseError {
    pub message: String,
    pub span: Span,
}

impl std::fmt::Display for ParseError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.message)
    }
}
impl std::error::Error for ParseError {}

/// Parse a `.calc.md` document. Returns the first error, matching the strict
/// CLI behavior; use [`parse_document_lenient`] to keep going and collect all
/// errors (the UI does this so one broken line does not blank the sheet).
pub fn parse_document(source: &str) -> Result<Document, ParseError> {
    let (doc, errors) = parse_impl(source);
    match errors.into_iter().next() {
        Some(first) => Err(first),
        None => Ok(doc),
    }
}

/// Parse a document, collecting every parse error and still returning as much
/// of the document as possible.
pub fn parse_document_lenient(source: &str) -> (Document, Vec<ParseError>) {
    parse_impl(source)
}

fn parse_impl(source: &str) -> (Document, Vec<ParseError>) {
    let registry = UnitRegistry::si();
    let mut doc = Document::default();
    let mut errors = Vec::new();
    let mut in_fence = false;
    let mut offset = 0usize;
    // Presentation directives written as HTML comments apply to the next block.
    let mut pending_align: Option<Align> = None;
    let mut pending_table_style = TableStyle::default();

    let lines: Vec<&str> = source.split_inclusive('\n').collect();
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        let line_len = line.len();
        let content = line.trim_end_matches(['\r', '\n']);
        let trimmed = content.trim_start();

        if let Some(info) = trimmed.strip_prefix("```").map(str::trim) {
            if info == "calc" {
                // A fenced block of definitions: collect lines until the closing fence.
                let mut j = i + 1;
                let mut line_off = offset + line_len;
                while j < lines.len() && !lines[j].trim_start().starts_with("```") {
                    let l = lines[j].trim_end_matches(['\r', '\n']);
                    match parse_definition_text(&registry, l.trim(), line_off) {
                        Ok(Some(def)) => doc.blocks.push(Block::Definition(def)),
                        Ok(None) => {}
                        Err(e) => errors.push(e),
                    }
                    line_off += lines[j].len();
                    j += 1;
                }
                offset = if j < lines.len() {
                    line_off + lines[j].len()
                } else {
                    line_off
                };
                i = if j < lines.len() { j + 1 } else { j };
                continue;
            }
            in_fence = !in_fence;
            offset += line_len;
            i += 1;
            continue;
        }
        if in_fence {
            offset += line_len;
            i += 1;
            continue;
        }

        // Comment directive: `<!-- @align center -->`, `<!-- @table layout=hug align=center -->`.
        if trimmed.starts_with("<!--") && trimmed.ends_with("-->") {
            let inner = trimmed
                .trim_start_matches("<!--")
                .trim_end_matches("-->")
                .trim();
            if let Some(rest) = inner
                .strip_prefix("@align")
                .or_else(|| inner.strip_prefix("align:"))
            {
                if let Some(a) = Align::parse(rest) {
                    pending_align = Some(a);
                }
            } else if let Some(rest) = inner
                .strip_prefix("@table")
                .or_else(|| inner.strip_prefix("table:"))
            {
                let mut style = TableStyle {
                    layout: TableLayout::Hug,
                    align: Align::Left,
                };
                for tok in rest.split_whitespace() {
                    if let Some((k, v)) = tok.split_once('=') {
                        match k {
                            "layout" => {
                                if let Some(l) = TableLayout::parse(v) {
                                    style.layout = l;
                                }
                            }
                            "align" => {
                                if let Some(a) = Align::parse(v) {
                                    style.align = a;
                                }
                            }
                            _ => {}
                        }
                    }
                }
                pending_table_style = style;
            }
            offset += line_len;
            i += 1;
            continue;
        }

        // Heading.
        let hash_count = trimmed.chars().take_while(|c| *c == '#').count();
        let after: Vec<char> = trimmed.chars().skip(hash_count).collect();
        if (1..=6).contains(&hash_count) && (after.is_empty() || after[0] == ' ') {
            let text: String = after.into_iter().collect::<String>().trim().to_string();
            if !text.is_empty() {
                let leading = content.len() - trimmed.len();
                let after_hash = trimmed.chars().skip(hash_count).collect::<String>();
                let spaces = after_hash.len() - after_hash.trim_start().len();
                let start = offset + leading + hash_count + spaces;
                let end = start + text.len();
                doc.blocks.push(Block::Heading {
                    level: hash_count as u8,
                    text,
                    span: Span::new(SourceId(0), start as u32, end as u32),
                    align: pending_align.take().unwrap_or_default(),
                });
            }
            offset += line_len;
            i += 1;
            continue;
        }

        // Table block: consecutive lines starting with '|'.
        if trimmed.starts_with('|') {
            let mut block = Vec::new();
            let mut block_offset = offset;
            while i < lines.len() && lines[i].trim_start().starts_with('|') {
                let row = lines[i].trim_end_matches(['\r', '\n']);
                block.push((block_offset, row));
                block_offset += lines[i].len();
                i += 1;
            }
            let table_span = Span::new(SourceId(0), block[0].0 as u32, block_offset as u32);
            offset = block_offset;
            let style = std::mem::take(&mut pending_table_style);
            match parse_table(&registry, &block, style, table_span) {
                Ok(Some(table)) => doc.blocks.push(Block::Table(table)),
                Ok(None) => {}
                Err(e) => errors.push(e),
            }
            continue;
        }

        // Plot directive: `@plot(...)`.
        if let Some(rest) = trimmed.strip_prefix("@plot") {
            if let Some(inner) = directive_body(rest) {
                match parse_plot_directive(&registry, inner, offset) {
                    Ok(plot) => doc.blocks.push(Block::Plot(plot)),
                    Err(e) => errors.push(e),
                }
            }
            offset += line_len;
            i += 1;
            continue;
        }

        // Generated table directive: `@table(...) { ... }` (possibly multi-line).
        if let Some(rest) = trimmed.strip_prefix("@table") {
            let mut directive = rest.trim().to_string();
            let mut j = i + 1;
            while j < lines.len() && !braces_balanced(&directive) {
                directive.push(' ');
                directive.push_str(lines[j].trim_end_matches(['\r', '\n']).trim());
                j += 1;
            }
            pending_align = None;
            pending_table_style = TableStyle::default();
            match parse_generated_table_directive(&registry, &directive, offset) {
                Ok(table) => doc.blocks.push(Block::GeneratedTable(table)),
                Err(e) => errors.push(e),
            }
            offset += lines[i..j].iter().map(|l| l.len()).sum::<usize>();
            i = j;
            continue;
        }

        // Paragraph text and/or inline definitions.
        let spans = inline_code_spans(content);
        if spans.is_empty() {
            let text = content.trim();
            if !text.is_empty() {
                let leading = content.len() - content.trim_start().len();
                let start = offset + leading;
                let end = start + text.len();
                doc.blocks.push(Block::Paragraph {
                    text: text.to_string(),
                    span: Span::new(SourceId(0), start as u32, end as u32),
                    align: pending_align.take().unwrap_or_default(),
                });
            }
        } else {
            let prose = strip_code_spans(content);
            let prose = prose.trim();
            if !prose.is_empty() {
                doc.blocks.push(Block::Paragraph {
                    text: prose.to_string(),
                    span: Span::new(SourceId(0), 0, 0),
                    align: pending_align.take().unwrap_or_default(),
                });
            }
            for (code_start, code) in spans {
                let abs = offset + code_start;
                match parse_definition_text(&registry, code, abs) {
                    Ok(Some(def)) => doc.blocks.push(Block::Definition(def)),
                    Ok(None) => {}
                    Err(e) => errors.push(e),
                }
            }
        }
        offset += line_len;
        i += 1;
    }

    (doc, errors)
}

/// Remove inline `` `code` `` spans from a line, keeping the surrounding prose.
fn strip_code_spans(line: &str) -> String {
    let mut out = String::new();
    let mut in_code = false;
    for ch in line.chars() {
        if ch == '`' {
            in_code = !in_code;
        } else if !in_code {
            out.push(ch);
        }
    }
    out
}

/// Extract inline `` `code` `` spans from a single line.
fn inline_code_spans(line: &str) -> Vec<(usize, &str)> {
    let mut spans = Vec::new();
    let mut i = 0usize;
    let bytes = line.as_bytes();
    while i < bytes.len() {
        if bytes[i] == b'`' {
            match line[i + 1..].find('`') {
                Some(j) => {
                    spans.push((i + 1, &line[i + 1..i + 1 + j]));
                    i = i + 1 + j + 1;
                }
                None => break,
            }
        } else {
            i += 1;
        }
    }
    spans
}

fn parse_definition_text(
    registry: &UnitRegistry,
    text: &str,
    base: usize,
) -> Result<Option<Definition>, ParseError> {
    let tokens = lex(text, base);
    if tokens.len() < 3 {
        return Ok(None);
    }
    let is_def = matches!(&tokens[0].kind, TokenKind::Ident(_) | TokenKind::CellRef(_))
        && matches!(&tokens[1].kind, TokenKind::Eq);
    if !is_def {
        return Ok(None);
    }
    let mut parser = Parser::new(tokens, registry);
    let mut def = parser.parse_definition()?;
    def.span = Span::new(SourceId(0), base as u32, (base + text.len()) as u32);
    Ok(Some(def))
}

fn parse_expr_str(registry: &UnitRegistry, text: &str, base: usize) -> Result<Expr, ParseError> {
    let tokens = lex(text, base);
    let mut parser = Parser::new(tokens, registry);
    parser.parse_expr()
}

fn parse_unit_str(registry: &UnitRegistry, text: &str) -> Result<UnitExpr, ParseError> {
    let tokens = lex(text, 0);
    let mut parser = Parser::new(tokens, registry);
    parser.parse_unit_expr()
}

fn is_builtin_function(name: &str) -> bool {
    matches!(
        name,
        "sqrt" | "sin" | "cos" | "tan" | "exp" | "ln" | "log" | "abs"
    )
}

/// Split a compact function application such as `sinP` into `("sin", "P")`.
fn split_builtin_prefix(name: &str) -> Option<(&str, &str)> {
    for func in ["sqrt", "sin", "cos", "tan", "exp", "ln", "log", "abs"] {
        if let Some(rest) = name.strip_prefix(func) {
            if !rest.is_empty() && rest.chars().next().is_some_and(|c| c.is_uppercase()) {
                return Some((func, rest));
            }
        }
    }
    None
}

/// True when every `{` has a matching `}` and at least one brace was seen.
fn braces_balanced(text: &str) -> bool {
    let mut depth = 0i32;
    let mut seen = false;
    for c in text.chars() {
        match c {
            '{' => {
                seen = true;
                depth += 1;
            }
            '}' => depth -= 1,
            _ => {}
        }
    }
    seen && depth == 0
}

/// Extract the text between a leading `(` and the last `)`.
fn directive_body(text: &str) -> Option<&str> {
    let inner = text.trim().strip_prefix('(')?;
    let close = inner.rfind(')')?;
    Some(&inner[..close])
}

fn parse_plot_directive(
    registry: &UnitRegistry,
    text: &str,
    base: usize,
) -> Result<PlotSpec, ParseError> {
    let tokens = lex(text, base);
    let mut parser = Parser::new(tokens, registry);
    // Table-backed plot: `table(name), x = col, y = col` (or `table(name), col, col`).
    if matches!(parser.peek_kind(), Some(TokenKind::Ident(name)) if name == "table") {
        parser.bump();
        parser.expect(TokenKind::LParen, "expected '(' after table")?;
        let table = parser.expect_ident("expected a table name")?;
        parser.expect(TokenKind::RParen, "expected ')' after table name")?;
        parser.expect(TokenKind::Comma, "expected ',' after table plot")?;
        let first = parser.expect_ident("expected the x column name")?;
        let (x, y) = if parser.peek_is(&TokenKind::Eq) {
            if first != "x" {
                return Err(parser.error("expected 'x = <column>' in table plot"));
            }
            parser.bump();
            let x_col = parser.expect_ident("expected the x column name")?;
            parser.expect(TokenKind::Comma, "expected ',' between x and y")?;
            let second = parser.expect_ident("expected 'y = <column>'")?;
            if second != "y" {
                return Err(parser.error("expected 'y = <column>' in table plot"));
            }
            parser.expect(TokenKind::Eq, "expected '=' in table plot")?;
            let y_col = parser.expect_ident("expected the y column name")?;
            (x_col, y_col)
        } else {
            parser.expect(TokenKind::Comma, "expected ',' between x and y columns")?;
            let y_col = parser.expect_ident("expected the y column name")?;
            (first, y_col)
        };
        return Ok(PlotSpec {
            series: PlotSeries::Table { table, x, y },
            independent: "x".to_string(),
            range: (0.0, 0.0),
            unit: None,
        });
    }
    let series = PlotSeries::Expr(parser.parse_expr()?);
    parser.expect(TokenKind::Comma, "expected ',' in plot directive")?;
    let independent = parser.expect_ident("expected an independent variable")?;
    parser.expect(TokenKind::Eq, "expected '=' in plot range")?;
    let start = parser.parse_number()?;
    parser.expect(TokenKind::Range, "expected '..' in plot range")?;
    let end = parser.parse_number()?;
    let unit = if parser.at_unit_start() {
        Some(parser.parse_unit_expr()?)
    } else {
        None
    };
    Ok(PlotSpec {
        series,
        independent,
        range: (start, end),
        unit,
    })
}

/// Split a single table row line into trimmed cells.
fn split_table_row(line: &str) -> Vec<String> {
    let mut s = line.trim();
    if let Some(rest) = s.strip_prefix('|') {
        s = rest;
    }
    if let Some(rest) = s.strip_suffix('|') {
        s = rest;
    }
    s.split('|').map(|c| c.trim().to_string()).collect()
}

/// Parse a table block: first line is the header, second the separator, the
/// rest are data rows.
fn parse_table(
    registry: &UnitRegistry,
    block: &[(usize, &str)],
    style: TableStyle,
    span: Span,
) -> Result<Option<Table>, ParseError> {
    if block.len() < 2 {
        return Ok(None);
    }
    let mut columns = Vec::new();
    for cell in &split_table_row(block[0].1) {
        columns.push(parse_header_cell(registry, cell, block[0].0)?);
    }
    let mut rows = Vec::new();
    for (row_offset, row_text) in &block[2..] {
        let cells = split_table_row_offsets(row_text);
        let mut row = Vec::with_capacity(cells.len());
        for (cell_start, cell) in &cells {
            row.push(parse_data_cell(registry, cell, *row_offset + *cell_start)?);
        }
        rows.push(row);
    }
    Ok(Some(Table {
        columns,
        rows,
        style,
        span,
    }))
}

fn parse_header_cell(
    registry: &UnitRegistry,
    cell: &str,
    offset: usize,
) -> Result<Column, ParseError> {
    let cell = cell.trim();
    if let Some(bracket) = cell.find('[') {
        let name = cell[..bracket].trim().to_string();
        let after = &cell[bracket + 1..];
        let close = after.find(']').ok_or_else(|| ParseError {
            message: "unterminated unit in table header".to_string(),
            span: Span::new(SourceId(0), offset as u32, offset as u32),
        })?;
        let unit_text = after[..close].trim();
        let unit = if unit_text.is_empty() {
            None
        } else {
            Some(parse_unit_str(registry, unit_text)?)
        };
        Ok(Column { name, unit })
    } else {
        Ok(Column {
            name: cell.to_string(),
            unit: None,
        })
    }
}

/// Split a table row into trimmed cells with their byte offsets in the row.
fn split_table_row_offsets(line: &str) -> Vec<(usize, &str)> {
    let mut out = Vec::new();
    let trimmed_line = line.trim_end();
    let start_scan = match trimmed_line.find('|') {
        Some(i) => i + 1,
        None => 0,
    };
    let end_scan = if trimmed_line.ends_with('|') && trimmed_line.len() > start_scan {
        trimmed_line.len() - 1
    } else {
        trimmed_line.len()
    };
    let mut seg_start = start_scan;
    let bytes = line.as_bytes();
    for i in start_scan..=end_scan {
        if i == end_scan || bytes.get(i) == Some(&b'|') {
            let seg = &line[seg_start..i];
            let lead = seg.len() - seg.trim_start().len();
            let trimmed = seg.trim();
            out.push((seg_start + lead, trimmed));
            seg_start = i + 1;
        }
    }
    out
}

fn parse_data_cell(
    registry: &UnitRegistry,
    cell: &str,
    cell_start: usize,
) -> Result<Cell, ParseError> {
    let cell = cell.trim();
    if cell.is_empty() {
        return Ok(Cell::Empty);
    }
    if let Some(without_open) = cell.strip_prefix('`') {
        let close = without_open.find('`').unwrap_or(without_open.len());
        let raw = &without_open[..close];
        let inner = raw.trim();
        if let Some(rest) = inner.strip_prefix('=') {
            let trimmed_rest = rest.trim();
            let raw_lead = raw.len() - raw.trim_start().len();
            let after_eq = rest.len() - trimmed_rest.len();
            let base = cell_start + 1 + raw_lead + 1 + after_eq;
            let expr = parse_expr_str(registry, trimmed_rest, base)?;
            let span = Span::new(SourceId(0), base as u32, (base + trimmed_rest.len()) as u32);
            return Ok(Cell::Formula { expr, span });
        }
        return Ok(Cell::Empty);
    }
    if let Ok(value) = cell.parse::<f64>() {
        let span = Span::new(
            SourceId(0),
            cell_start as u32,
            (cell_start + cell.len()) as u32,
        );
        return Ok(Cell::Literal { value, span });
    }
    Ok(Cell::Empty)
}

fn parse_generated_table_directive(
    registry: &UnitRegistry,
    text: &str,
    base: usize,
) -> Result<GeneratedTable, ParseError> {
    let tokens = lex(text, base);
    let mut parser = Parser::new(tokens, registry);
    parser.expect(TokenKind::LParen, "expected '(' in @table")?;

    let first = parser.expect_ident("expected a table name or independent variable")?;
    let (name, independent) = if parser.peek_is(&TokenKind::Comma) {
        parser.bump();
        let ind = parser.expect_ident("expected an independent variable")?;
        (Some(first), ind)
    } else {
        (None, first)
    };

    parser.expect(TokenKind::Eq, "expected '=' in @table range")?;
    let start = parser.parse_number()?;
    parser.expect(TokenKind::Range, "expected '..' in @table range")?;
    let end = parser.parse_number()?;
    let unit = if parser.at_unit_start() {
        Some(parser.parse_unit_expr()?)
    } else {
        None
    };
    let step = if parser.peek_ident_is("step") {
        parser.bump();
        Some(parser.parse_number()?)
    } else {
        None
    };
    parser.expect(TokenKind::RParen, "expected ')' in @table")?;
    parser.expect(TokenKind::LBrace, "expected '{' with table columns")?;
    let columns = parse_column_list(&mut parser)?;
    parser.expect(TokenKind::RBrace, "expected '}' to close @table")?;

    Ok(GeneratedTable {
        name,
        independent,
        range: (start, end),
        step,
        unit,
        columns,
    })
}

fn parse_column_list(parser: &mut Parser) -> Result<Vec<ColumnTree>, ParseError> {
    let mut columns = Vec::new();
    loop {
        columns.push(parse_column_tree(parser)?);
        if parser.peek_is(&TokenKind::Comma) {
            parser.bump();
        } else if parser.peek_is(&TokenKind::RBrace) {
            break;
        }
    }
    Ok(columns)
}

fn parse_column_tree(parser: &mut Parser) -> Result<ColumnTree, ParseError> {
    if parser.peek_ident_is("group") {
        parser.bump();
        let label = parser.expect_string("expected a group label in quotes")?;
        parser.expect(TokenKind::LBrace, "expected '{' after group label")?;
        let children = parse_column_list(parser)?;
        parser.expect(TokenKind::RBrace, "expected '}' to close group")?;
        Ok(ColumnTree::Group { label, children })
    } else {
        let name = parser.expect_ident("expected a column name")?;
        parser.expect(TokenKind::Eq, "expected '=' after column name")?;
        let formula = parser.parse_expr()?;
        let target_unit = if parser.peek_is(&TokenKind::Arrow) {
            parser.bump();
            Some(parser.parse_unit_expr()?)
        } else {
            None
        };
        Ok(ColumnTree::Leaf(GeneratedColumn {
            name,
            formula,
            target_unit,
        }))
    }
}

fn split_cell_ref(text: &str) -> (String, u32) {
    let digit_pos = text
        .find(|c: char| c.is_ascii_digit())
        .unwrap_or(text.len());
    let (col, row) = text.split_at(digit_pos);
    (col.to_string(), row.parse::<u32>().unwrap_or(0))
}

/// A classified formula token ("pill") with its byte span into the source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Pill {
    pub kind: PillKind,
    pub start: u32,
    pub end: u32,
}

/// The visual kind of a formula token, for rendering colored pills.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PillKind {
    Number,
    Variable,
    Function,
    Unit,
    CellRef,
    String,
    Operator,
    Punct,
}

/// Classify every inline code-span token in `source` into pills for the frontend.
pub fn pills(source: &str) -> Vec<Pill> {
    let registry = UnitRegistry::si();
    let mut out = Vec::new();
    let mut offset = 0usize;
    for line in source.split_inclusive('\n') {
        let content = line.trim_end_matches(['\r', '\n']);
        for (code_start, code) in inline_code_spans(content) {
            let base = offset + code_start;
            let tokens = lex(code, base);
            let kinds = classify_pills(&tokens, &registry);
            for (t, kind) in tokens.iter().zip(kinds) {
                out.push(Pill {
                    kind,
                    start: t.span.start,
                    end: t.span.end,
                });
            }
        }
        offset += line.len();
    }
    out
}

/// Classify a token stream into pill kinds, tracking unit-suffix position so
/// that e.g. `g` in `2 * g` stays a variable while `m` in `-> m^3/s` is a unit.
fn classify_pills(tokens: &[Token], registry: &UnitRegistry) -> Vec<PillKind> {
    use TokenKind::*;
    let mut kinds = Vec::with_capacity(tokens.len());
    let mut in_unit = false;
    let mut after_number = false;
    for (i, t) in tokens.iter().enumerate() {
        let kind = match &t.kind {
            Number(_) => {
                after_number = true;
                PillKind::Number
            }
            CellRef(_) => {
                after_number = false;
                PillKind::CellRef
            }
            Str(_) => {
                after_number = false;
                PillKind::String
            }
            Ident(name) => {
                if in_unit {
                    PillKind::Unit
                } else if after_number && registry.get(name).is_some() {
                    in_unit = true;
                    after_number = false;
                    PillKind::Unit
                } else if matches!(tokens.get(i + 1), Some(Token { kind: LParen, .. })) {
                    after_number = false;
                    PillKind::Function
                } else {
                    after_number = false;
                    PillKind::Variable
                }
            }
            Arrow => {
                in_unit = true;
                after_number = false;
                PillKind::Operator
            }
            Star | Slash | Caret => {
                after_number = false;
                PillKind::Operator
            }
            Plus | Minus | Eq | Range | At => {
                in_unit = false;
                after_number = false;
                PillKind::Operator
            }
            LParen | RParen | Comma | LBrace | RBrace => {
                in_unit = false;
                after_number = false;
                PillKind::Punct
            }
        };
        kinds.push(kind);
    }
    kinds
}

struct Parser<'a> {
    tokens: Vec<Token>,
    pos: usize,
    registry: &'a UnitRegistry,
}

impl<'a> Parser<'a> {
    fn new(tokens: Vec<Token>, registry: &'a UnitRegistry) -> Self {
        Parser {
            tokens,
            pos: 0,
            registry,
        }
    }

    fn peek(&self) -> Option<&Token> {
        self.tokens.get(self.pos)
    }

    fn peek_kind(&self) -> Option<&TokenKind> {
        self.peek().map(|t| &t.kind)
    }

    fn peek_is(&self, kind: &TokenKind) -> bool {
        self.peek_kind() == Some(kind)
    }

    fn bump(&mut self) -> Option<Token> {
        let t = self.tokens.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }

    fn error(&self, message: impl Into<String>) -> ParseError {
        let span = self
            .peek()
            .map(|t| t.span)
            .unwrap_or_else(|| Span::new(SourceId(0), 0, 0));
        ParseError {
            message: message.into(),
            span,
        }
    }

    fn expect(&mut self, kind: TokenKind, message: &str) -> Result<(), ParseError> {
        if self.peek_is(&kind) {
            self.bump();
            Ok(())
        } else {
            Err(self.error(message))
        }
    }

    fn expect_ident(&mut self, message: &str) -> Result<String, ParseError> {
        match self.peek_kind().cloned() {
            Some(TokenKind::Ident(name)) => {
                self.bump();
                Ok(name)
            }
            _ => Err(self.error(message)),
        }
    }

    fn expect_string(&mut self, message: &str) -> Result<String, ParseError> {
        match self.peek_kind().cloned() {
            Some(TokenKind::Str(s)) => {
                self.bump();
                Ok(s)
            }
            _ => Err(self.error(message)),
        }
    }

    fn peek_ident_is(&self, name: &str) -> bool {
        match self.peek_kind() {
            Some(TokenKind::Ident(s)) => s.as_str() == name,
            _ => false,
        }
    }

    fn parse_number(&mut self) -> Result<f64, ParseError> {
        match self.peek_kind().cloned() {
            Some(TokenKind::Number(value)) => {
                self.bump();
                Ok(value)
            }
            Some(other) => Err(self.error(format!("expected a number, found {other:?}"))),
            None => Err(self.error("expected a number, found end of input")),
        }
    }

    fn parse_definition(&mut self) -> Result<Definition, ParseError> {
        let name = match self.peek_kind().cloned() {
            Some(TokenKind::Ident(name)) | Some(TokenKind::CellRef(name)) => {
                self.bump();
                name
            }
            _ => return Err(self.error("expected a variable name")),
        };
        self.expect(TokenKind::Eq, "expected '='")?;
        let value = self.parse_expr()?;
        let target_unit = if self.peek_is(&TokenKind::Arrow) {
            self.bump();
            Some(self.parse_unit_expr()?)
        } else {
            None
        };
        Ok(Definition {
            name,
            value,
            target_unit,
            span: Span::new(SourceId(0), 0, 0),
        })
    }

    fn parse_expr(&mut self) -> Result<Expr, ParseError> {
        self.parse_additive()
    }

    fn parse_additive(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_multiplicative()?;
        loop {
            if self.peek_is(&TokenKind::Plus) {
                self.bump();
                let rhs = self.parse_multiplicative()?;
                lhs = Expr::Binary {
                    op: BinOp::Add,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                };
            } else if self.peek_is(&TokenKind::Minus) {
                self.bump();
                let rhs = self.parse_multiplicative()?;
                lhs = Expr::Binary {
                    op: BinOp::Sub,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                };
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    fn parse_multiplicative(&mut self) -> Result<Expr, ParseError> {
        let mut lhs = self.parse_power()?;
        loop {
            if self.peek_is(&TokenKind::Star) {
                self.bump();
                let rhs = self.parse_power()?;
                lhs = Expr::Binary {
                    op: BinOp::Mul,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                };
            } else if self.peek_is(&TokenKind::Slash) {
                self.bump();
                let rhs = self.parse_power()?;
                lhs = Expr::Binary {
                    op: BinOp::Div,
                    lhs: Box::new(lhs),
                    rhs: Box::new(rhs),
                };
            } else {
                break;
            }
        }
        Ok(lhs)
    }

    fn parse_power(&mut self) -> Result<Expr, ParseError> {
        let base = self.parse_unary()?;
        if self.peek_is(&TokenKind::Caret) {
            self.bump();
            // Right-associative: a^b^c == a^(b^c).
            let exp = self.parse_power()?;
            return Ok(Expr::Binary {
                op: BinOp::Pow,
                lhs: Box::new(base),
                rhs: Box::new(exp),
            });
        }
        Ok(base)
    }

    fn parse_unary(&mut self) -> Result<Expr, ParseError> {
        if self.peek_is(&TokenKind::Minus) {
            self.bump();
            let expr = self.parse_unary()?;
            return Ok(Expr::Neg(Box::new(expr)));
        }
        self.parse_primary()
    }

    fn parse_primary(&mut self) -> Result<Expr, ParseError> {
        match self.peek_kind().cloned() {
            Some(TokenKind::Number(value)) => {
                self.bump();
                let unit = if self.at_unit_start() {
                    Some(self.parse_unit_expr()?)
                } else {
                    None
                };
                Ok(Expr::Quantity { value, unit })
            }
            Some(TokenKind::Ident(name)) => {
                self.bump();
                if self.peek_is(&TokenKind::LParen) {
                    self.bump();
                    let mut args = Vec::new();
                    if !self.peek_is(&TokenKind::RParen) {
                        loop {
                            args.push(self.parse_expr()?);
                            if self.peek_is(&TokenKind::Comma) {
                                self.bump();
                            } else {
                                break;
                            }
                        }
                    }
                    self.expect(TokenKind::RParen, "expected ')'")?;
                    Ok(Expr::Call { name, args })
                } else if is_builtin_function(&name) && self.starts_primary() {
                    // Calculator/Mathcad-style application without parentheses:
                    // `sin P`, `sqrt 4`.
                    let arg = self.parse_unary()?;
                    Ok(Expr::Call {
                        name,
                        args: vec![arg],
                    })
                } else if let Some((func, arg)) = split_builtin_prefix(&name) {
                    // Compact form: `sinP` means `sin(P)`.
                    Ok(Expr::Call {
                        name: func.to_string(),
                        args: vec![Expr::Var(arg.to_string())],
                    })
                } else {
                    Ok(Expr::Var(name))
                }
            }
            Some(TokenKind::CellRef(text)) => {
                self.bump();
                let (col, row) = split_cell_ref(&text);
                Ok(Expr::CellRef(ColumnRef::Absolute { col, row }))
            }
            Some(TokenKind::At) => {
                self.bump();
                let col = self.expect_ident("expected a column name after '@'")?;
                Ok(Expr::CellRef(ColumnRef::Current { col }))
            }
            Some(TokenKind::LParen) => {
                self.bump();
                let expr = self.parse_expr()?;
                self.expect(TokenKind::RParen, "expected ')'")?;
                Ok(expr)
            }
            Some(other) => Err(self.error(format!("unexpected token {other:?}"))),
            None => Err(self.error("unexpected end of input")),
        }
    }

    fn starts_primary(&self) -> bool {
        matches!(
            self.peek_kind(),
            Some(
                TokenKind::Number(_)
                    | TokenKind::Ident(_)
                    | TokenKind::CellRef(_)
                    | TokenKind::LParen
                    | TokenKind::At
                    | TokenKind::Minus
            )
        )
    }

    fn at_unit_start(&self) -> bool {
        match self.peek_kind().cloned() {
            Some(TokenKind::Ident(name)) => self.registry.get(&name).is_some(),
            _ => false,
        }
    }

    fn parse_unit_expr(&mut self) -> Result<UnitExpr, ParseError> {
        let mut expr = self.parse_unit_term()?;
        loop {
            if self.peek_is(&TokenKind::Star) {
                self.bump();
                let rhs = self.parse_unit_term()?;
                expr = expr * rhs;
            } else if self.peek_is(&TokenKind::Slash) {
                self.bump();
                let rhs = self.parse_unit_term()?;
                expr = expr / rhs;
            } else {
                break;
            }
        }
        Ok(expr)
    }

    fn parse_unit_term(&mut self) -> Result<UnitExpr, ParseError> {
        let name = self.expect_unit_symbol()?;
        let unit = match self.registry.get(&name) {
            Some(u) => u,
            None => return Err(self.error(format!("unknown unit '{name}'"))),
        };
        let mut expr = unit.as_expr();
        if self.peek_is(&TokenKind::Caret) {
            self.bump();
            let exp = self.parse_unit_exponent()?;
            expr = expr.pow(exp);
        }
        Ok(expr)
    }

    fn expect_unit_symbol(&mut self) -> Result<String, ParseError> {
        match self.peek_kind().cloned() {
            Some(TokenKind::Ident(name)) if self.registry.get(&name).is_some() => {
                self.bump();
                Ok(name)
            }
            _ => Err(self.error("expected a unit symbol")),
        }
    }

    fn parse_unit_exponent(&mut self) -> Result<f64, ParseError> {
        let neg = if self.peek_is(&TokenKind::Minus) {
            self.bump();
            true
        } else {
            false
        };
        match self.peek_kind().cloned() {
            Some(TokenKind::Number(v)) => {
                self.bump();
                Ok(if neg { -v } else { v })
            }
            Some(other) => Err(self.error(format!("expected an exponent, found {other:?}"))),
            None => Err(self.error("expected an exponent, found end of input")),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_definition_with_unit() {
        let doc = parse_document("`b = 12.5 m`").unwrap();
        let defs: Vec<_> = doc.definitions().collect();
        assert_eq!(defs.len(), 1);
        let def = defs[0];
        assert_eq!(def.name, "b");
        assert!(matches!(&def.value, Expr::Quantity { value, unit: Some(_) } if *value == 12.5));
        assert!(def.target_unit.is_none());
    }

    #[test]
    fn parses_weir_document() {
        let src = include_str!("../../../fixtures/weir.calc.md");
        let doc = parse_document(src).unwrap();
        let defs: Vec<_> = doc.definitions().collect();
        assert_eq!(defs.len(), 5);
        let names: Vec<&str> = defs.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["b", "H", "mu", "g", "Q"]);
        assert!(defs[4].target_unit.is_some());
        let tables: Vec<_> = doc.tables().collect();
        assert_eq!(tables.len(), 1);
        assert_eq!(tables[0].columns.len(), 3);
        assert_eq!(tables[0].rows.len(), 3);
    }

    #[test]
    fn parses_power_and_function() {
        let doc = parse_document("`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`").unwrap();
        let q = doc.definitions().next().unwrap();
        assert_eq!(q.name, "Q");
        assert!(q.target_unit.is_some());
        assert!(matches!(&q.value, Expr::Binary { op: BinOp::Mul, .. }));
    }

    #[test]
    fn parses_cell_references_in_formula() {
        let doc = parse_document("`x = A2 + @H * 3`").unwrap();
        let expr = &doc.definitions().next().unwrap().value;
        assert!(matches!(expr, Expr::Binary { op: BinOp::Add, .. }));
    }

    #[test]
    fn pills_classify_variables_functions_and_units() {
        let src = "`Q = mu * b * sqrt(2 * g) * H^(3/2) -> m^3/s`";
        let kinds: Vec<PillKind> = pills(src).iter().map(|p| p.kind).collect();
        assert_eq!(kinds[0], PillKind::Variable); // Q
        assert_eq!(kinds[1], PillKind::Operator); // =
        assert_eq!(kinds[6], PillKind::Function); // sqrt
        assert_eq!(kinds[10], PillKind::Variable); // g (gravity, not the gram unit)
        assert_eq!(*kinds.last().unwrap(), PillKind::Unit); // s
    }

    #[test]
    fn parses_calc_fence_block() {
        let src = "```calc\nb = 12.5 m\nH = 2.4 m\nmu = 0.385\n```\n";
        let doc = parse_document(src).unwrap();
        let names: Vec<&str> = doc.definitions().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["b", "H", "mu"]);
    }

    #[test]
    fn parses_table_cell_formula() {
        let src = "| H [m] | Q [m^3/s] |\n| :--- | :--- |\n| 0.5 | `= mu * A2^(3/2)` |\n";
        let doc = parse_document(src).unwrap();
        let tables: Vec<_> = doc.tables().collect();
        assert_eq!(tables.len(), 1);
        let table = tables[0];
        assert_eq!(table.columns[0].name, "H");
        assert!(table.columns[0].unit.is_some());
        match &table.rows[0][0] {
            Cell::Literal { value, span } => {
                assert!((*value - 0.5).abs() < 1e-12);
                assert_eq!(&src[span.start as usize..span.end as usize], "0.5");
            }
            other => panic!("expected literal, got {other:?}"),
        }
        match &table.rows[0][1] {
            Cell::Formula { span, .. } => {
                assert_eq!(
                    &src[span.start as usize..span.end as usize],
                    "mu * A2^(3/2)"
                );
            }
            other => panic!("expected formula, got {other:?}"),
        }
    }

    #[test]
    fn parses_table_backed_plot() {
        let src = "@plot(table(q_h), x = H, y = Q)\n";
        let doc = parse_document(src).unwrap();
        let spec = doc.plots().next().unwrap();
        assert_eq!(
            spec.series,
            PlotSeries::Table {
                table: "q_h".into(),
                x: "H".into(),
                y: "Q".into(),
            }
        );
    }

    #[test]
    fn parses_function_application_without_parentheses() {
        let doc = parse_document("`P = 1`\n`a = sinP`\n`b = sin P`\n").unwrap();
        let defs: Vec<_> = doc.definitions().collect();
        assert!(matches!(
            &defs[1].value,
            Expr::Call { name, args } if name == "sin" && matches!(&args[0], Expr::Var(v) if v == "P")
        ));
        assert!(matches!(
            &defs[2].value,
            Expr::Call { name, args } if name == "sin" && matches!(&args[0], Expr::Var(v) if v == "P")
        ));
    }

    #[test]
    fn parses_affine_temperature_units() {
        let src = "`t = 20 °C`\n`f = 68 °F`\n";
        let doc = parse_document(src).unwrap();
        let defs: Vec<_> = doc.definitions().collect();
        assert_eq!(defs.len(), 2);
        let unit = match &defs[0].value {
            Expr::Quantity { unit: Some(u), .. } => *u,
            other => panic!("expected quantity, got {other:?}"),
        };
        assert_eq!(unit.to_string(), "°C");
    }

    #[test]
    fn parses_alignment_and_table_style_directives() {
        let src = "<!-- @align center -->\n# Centered\n\nBody\n\n<!-- @table layout=fixed align=right -->\n| H [m] | Q |\n| :--- | :--- |\n| 1 | 2 |\n";
        let doc = parse_document(src).unwrap();
        match &doc.blocks[0] {
            Block::Heading { text, align, .. } => {
                assert_eq!(text, "Centered");
                assert_eq!(*align, Align::Center);
            }
            other => panic!("expected heading, got {other:?}"),
        }
        match &doc.blocks[1] {
            Block::Paragraph { align, .. } => assert_eq!(*align, Align::Left),
            other => panic!("expected paragraph, got {other:?}"),
        }
        match &doc.blocks[2] {
            Block::Table(table) => {
                assert_eq!(table.style.layout, TableLayout::Fixed);
                assert_eq!(table.style.align, Align::Right);
                assert!(table.span.end > table.span.start);
            }
            other => panic!("expected table, got {other:?}"),
        }
    }

    #[test]
    fn lenient_parse_keeps_good_blocks_after_errors() {
        let src = "`a = 1`\n| H [m | Q |\n| :--- | :--- |\n| 1 | 2 |\n`b = 2`\n";
        let (doc, errors) = parse_document_lenient(src);
        assert!(!errors.is_empty());
        assert!(parse_document(src).is_err());
        let names: Vec<_> = doc.definitions().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["a", "b"]);
    }
}

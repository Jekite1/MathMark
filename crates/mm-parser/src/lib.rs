//! Document and formula parser producing the AST.
//!
//! Iteration 1 extracts inline `` `name = expr` `` definitions from a `.calc.md`
//! document. Headings, prose, tables and `@plot`/fence blocks are recognized and
//! skipped for now; tables and plots are wired up in later iterations.

use mm_ast::{BinOp, Definition, Document, Expr};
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

/// Parse a `.calc.md` document into its definitions (in source order).
pub fn parse_document(source: &str) -> Result<Document, ParseError> {
    let registry = UnitRegistry::si();
    let mut doc = Document::default();
    let mut in_fence = false;
    let mut offset = 0usize;

    for line in source.split_inclusive('\n') {
        let line_len = line.len();
        let content = line.trim_end_matches(['\r', '\n']);
        let trimmed = content.trim_start();

        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            offset += line_len;
            continue;
        }
        if in_fence {
            offset += line_len;
            continue;
        }
        // Table rows are deferred to Iteration 2.
        if trimmed.starts_with('|') {
            offset += line_len;
            continue;
        }

        for (code_start, code) in inline_code_spans(content) {
            let abs = offset + code_start;
            if let Some(def) = parse_definition_text(&registry, code, abs)? {
                doc.definitions.push(def);
            }
        }
        offset += line_len;
    }

    Ok(doc)
}

/// Extract inline `` `code` `` spans from a single line, returning the byte
/// offset of the code content (relative to the line) and its text.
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
    // Shape: Ident '=' ...
    let is_def =
        matches!(&tokens[0].kind, TokenKind::Ident(_)) && matches!(&tokens[1].kind, TokenKind::Eq);
    if !is_def {
        return Ok(None);
    }
    let mut parser = Parser::new(tokens, registry);
    Ok(Some(parser.parse_definition()?))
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

    fn parse_definition(&mut self) -> Result<Definition, ParseError> {
        let name = self.expect_ident("expected a variable name")?;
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
                } else {
                    Ok(Expr::Var(name))
                }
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
        let doc = parse_document("`b = 12.5 м`").unwrap();
        assert_eq!(doc.definitions.len(), 1);
        let def = &doc.definitions[0];
        assert_eq!(def.name, "b");
        assert!(matches!(&def.value, Expr::Quantity { value, unit: Some(_) } if *value == 12.5));
        assert!(def.target_unit.is_none());
    }

    #[test]
    fn parses_weir_document() {
        let src = include_str!("../../../fixtures/weir.calc.md");
        let doc = parse_document(src).unwrap();
        assert_eq!(doc.definitions.len(), 5);
        let names: Vec<&str> = doc.definitions.iter().map(|d| d.name.as_str()).collect();
        assert_eq!(names, ["b", "H", "mu", "g", "Q"]);
        assert!(doc.definitions[4].target_unit.is_some());
    }

    #[test]
    fn parses_power_and_function() {
        let doc = parse_document("`Q = mu * b * sqrt(2 * g) * H^(3/2) -> м^3/с`").unwrap();
        let q = &doc.definitions[0];
        assert_eq!(q.name, "Q");
        assert!(q.target_unit.is_some());
        assert!(matches!(&q.value, Expr::Binary { op: BinOp::Mul, .. }));
    }
}

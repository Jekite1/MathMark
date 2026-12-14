//! Formula tokenizer producing typed, spanned tokens — the "pills" the frontend
//! renders. Spans are byte offsets into the containing source.

use mm_util::{SourceId, Span};

#[derive(Debug, Clone, PartialEq)]
pub enum TokenKind {
    Number(f64),
    Ident(String),
    /// An absolute cell reference such as `A2` (letters followed by digits).
    CellRef(String),
    /// A quoted string literal (`"..."`), used for group labels.
    Str(String),
    /// The `@` prefix for a row-relative column reference (`@H`).
    At,
    Plus,
    Minus,
    Star,
    Slash,
    Caret,
    Eq,
    Arrow,
    Range,
    LParen,
    RParen,
    Comma,
    LBrace,
    RBrace,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
}

/// Tokenize `input`, producing spans offset by `base` bytes.
pub fn lex(input: &str, base: usize) -> Vec<Token> {
    let chars: Vec<(usize, char)> = input.char_indices().collect();
    let source = SourceId(0);
    let mut tokens = Vec::new();
    let mut i = 0usize;

    while i < chars.len() {
        let (pos, c) = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        let start = pos;

        // Number literal.
        if c.is_ascii_digit()
            || (c == '.' && i + 1 < chars.len() && chars[i + 1].1.is_ascii_digit())
        {
            let end_i = lex_number(&chars, i);
            let end = if end_i < chars.len() {
                chars[end_i].0
            } else {
                input.len()
            };
            let text = &input[start..end];
            if let Ok(value) = text.parse::<f64>() {
                tokens.push(Token {
                    kind: TokenKind::Number(value),
                    span: Span::new(source, (base + start) as u32, (base + end) as u32),
                });
            }
            i = end_i;
            continue;
        }

        // Identifier (Unicode alphabetic or degree sign start, alphanumeric +
        // '_' continue; the degree sign enables units like °C / °F).
        if c == '_' || c == '°' || c.is_alphabetic() {
            i += 1;
            while i < chars.len() {
                let (_, nc) = chars[i];
                if nc.is_alphanumeric() || nc == '_' {
                    i += 1;
                } else {
                    break;
                }
            }
            let end = if i < chars.len() {
                chars[i].0
            } else {
                input.len()
            };
            let text = &input[start..end];
            let kind = if is_cell_ref(text) {
                TokenKind::CellRef(text.to_string())
            } else {
                TokenKind::Ident(text.to_string())
            };
            tokens.push(Token {
                kind,
                span: Span::new(source, (base + start) as u32, (base + end) as u32),
            });
            continue;
        }

        // String literal `"..."`.
        if c == '"' {
            let mut j = i + 1;
            let mut s = String::new();
            while j < chars.len() && chars[j].1 != '"' {
                s.push(chars[j].1);
                j += 1;
            }
            let end = if j < chars.len() {
                chars[j].0 + 1
            } else {
                input.len()
            };
            tokens.push(Token {
                kind: TokenKind::Str(s),
                span: Span::new(source, (base + start) as u32, (base + end) as u32),
            });
            i = if j < chars.len() { j + 1 } else { j };
            continue;
        }

        // Range `..`.
        if c == '.' && i + 1 < chars.len() && chars[i + 1].1 == '.' {
            let end = chars[i + 1].0 + 1;
            tokens.push(Token {
                kind: TokenKind::Range,
                span: Span::new(source, (base + start) as u32, (base + end) as u32),
            });
            i += 2;
            continue;
        }

        // Arrow `->`.
        if c == '-' && i + 1 < chars.len() && chars[i + 1].1 == '>' {
            let end = chars[i + 1].0 + '>'.len_utf8();
            tokens.push(Token {
                kind: TokenKind::Arrow,
                span: Span::new(source, (base + start) as u32, (base + end) as u32),
            });
            i += 2;
            continue;
        }

        let kind = match c {
            '+' => TokenKind::Plus,
            '-' => TokenKind::Minus,
            '*' => TokenKind::Star,
            '/' => TokenKind::Slash,
            '^' => TokenKind::Caret,
            '=' => TokenKind::Eq,
            '@' => TokenKind::At,
            '(' => TokenKind::LParen,
            ')' => TokenKind::RParen,
            ',' => TokenKind::Comma,
            '{' => TokenKind::LBrace,
            '}' => TokenKind::RBrace,
            _ => {
                // Unknown character: skip for now (diagnostics come later).
                i += 1;
                continue;
            }
        };
        let end = pos + c.len_utf8();
        tokens.push(Token {
            kind,
            span: Span::new(source, (base + start) as u32, (base + end) as u32),
        });
        i += 1;
    }

    tokens
}

/// Consume a numeric literal (integer / decimal / scientific), returning the
/// index just past it.
fn lex_number(chars: &[(usize, char)], start: usize) -> usize {
    let mut i = start;
    while i < chars.len() && chars[i].1.is_ascii_digit() {
        i += 1;
    }
    // Only treat '.' as a decimal point when followed by a digit, so `0..3`
    // lexes as Number(0) then Range rather than `0.`.
    if i < chars.len() && chars[i].1 == '.' {
        let after = i + 1;
        if after < chars.len() && chars[after].1.is_ascii_digit() {
            i = after;
            while i < chars.len() && chars[i].1.is_ascii_digit() {
                i += 1;
            }
        }
    }
    if i < chars.len() && (chars[i].1 == 'e' || chars[i].1 == 'E') {
        let mut k = i + 1;
        if k < chars.len() && (chars[k].1 == '+' || chars[k].1 == '-') {
            k += 1;
        }
        let mut kk = k;
        while kk < chars.len() && chars[kk].1.is_ascii_digit() {
            kk += 1;
        }
        if kk > k {
            i = kk;
        }
    }
    i
}

/// True when `text` looks like an absolute cell reference (`A2`): one or more
/// ASCII letters followed by one or more ASCII digits.
fn is_cell_ref(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() && bytes[i].is_ascii_alphabetic() {
        i += 1;
    }
    i > 0 && i < bytes.len() && bytes[i..].iter().all(|b| b.is_ascii_digit())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(input: &str) -> Vec<TokenKind> {
        lex(input, 0).into_iter().map(|t| t.kind).collect()
    }

    #[test]
    fn tokenizes_weir_formula() {
        let toks = kinds("mu * b * sqrt(2 * g) * H^(3/2)");
        assert_eq!(toks.len(), 18);
        assert!(matches!(&toks[0], TokenKind::Ident(s) if s == "mu"));
        assert!(matches!(&toks[4], TokenKind::Ident(s) if s == "sqrt"));
        assert!(matches!(&toks[5], TokenKind::LParen));
        assert!(matches!(&toks[6], TokenKind::Number(v) if *v == 2.0));
        assert!(matches!(&toks[8], TokenKind::Ident(s) if s == "g"));
        assert!(matches!(&toks[11], TokenKind::Ident(s) if s == "H"));
        assert!(matches!(&toks[12], TokenKind::Caret));
    }

    #[test]
    fn tokenizes_quantity_with_unit_and_spans() {
        let toks = lex("12.5 m", 0);
        assert_eq!(toks.len(), 2);
        assert!(matches!(toks[0].kind, TokenKind::Number(v) if v == 12.5));
        assert!(matches!(&toks[1].kind, TokenKind::Ident(s) if s == "m"));
        assert_eq!(toks[1].span.start, 5);
        assert_eq!(toks[1].span.end, 6);
    }

    #[test]
    fn tokenizes_arrow_and_unit_power() {
        let toks = kinds("-> m^3/s");
        assert_eq!(toks.len(), 6);
        assert_eq!(toks[0], TokenKind::Arrow);
        assert!(matches!(&toks[1], TokenKind::Ident(s) if s == "m"));
        assert_eq!(toks[2], TokenKind::Caret);
        assert!(matches!(toks[3], TokenKind::Number(v) if v == 3.0));
        assert_eq!(toks[4], TokenKind::Slash);
        assert!(matches!(&toks[5], TokenKind::Ident(s) if s == "s"));
    }

    #[test]
    fn tokenizes_cell_references() {
        let toks = kinds("A2 + @H");
        assert_eq!(toks.len(), 4);
        assert!(matches!(&toks[0], TokenKind::CellRef(s) if s == "A2"));
        assert_eq!(toks[1], TokenKind::Plus);
        assert_eq!(toks[2], TokenKind::At);
        assert!(matches!(&toks[3], TokenKind::Ident(s) if s == "H"));
    }

    #[test]
    fn distinguishes_variables_from_cell_refs() {
        // "mu" (letters only) is an Ident; "A2" (letters + digits) is a CellRef.
        let toks = kinds("mu A2");
        assert!(matches!(&toks[0], TokenKind::Ident(s) if s == "mu"));
        assert!(matches!(&toks[1], TokenKind::CellRef(s) if s == "A2"));
    }

    #[test]
    fn base_offset_shifts_spans() {
        let toks = lex("b", 100);
        assert_eq!(toks[0].span.start, 100);
        assert_eq!(toks[0].span.end, 101);
    }

    #[test]
    fn unicode_ident_spans_are_byte_offsets() {
        // 'λ' (Greek lambda) is 2 bytes but a single alphabetic character.
        let toks = lex("λ", 0);
        assert_eq!(toks.len(), 1);
        assert!(matches!(&toks[0].kind, TokenKind::Ident(s) if s == "λ"));
        assert_eq!(toks[0].span.start, 0);
        assert_eq!(toks[0].span.end, 2);
    }
}

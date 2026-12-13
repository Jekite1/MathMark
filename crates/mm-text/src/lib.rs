//! Source text buffer with byte-offset ↔ line/column mapping.
//!
//! Iteration 0 stores an owned [`String`] plus a line-start index. If large
//! documents later need cheap edits, this can be swapped for a rope behind the
//! same public API without touching consumers.

use mm_util::{SourceId, Span};

/// An immutable source buffer.
#[derive(Debug, Clone)]
pub struct Buffer {
    id: SourceId,
    text: String,
    /// Byte offset of the start of each line; always begins with `0`.
    line_starts: Vec<usize>,
}

impl Buffer {
    pub fn new(id: SourceId, text: String) -> Self {
        let mut line_starts = vec![0usize];
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                line_starts.push(i + 1);
            }
        }
        Self {
            id,
            text,
            line_starts,
        }
    }

    pub fn id(&self) -> SourceId {
        self.id
    }

    pub fn as_str(&self) -> &str {
        &self.text
    }

    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    /// Number of lines. A trailing newline starts an additional (empty) line.
    pub fn line_count(&self) -> usize {
        self.line_starts.len()
    }

    /// 1-based `(line, column)` for a byte offset. Columns count Unicode scalar
    /// values, not bytes.
    pub fn line_col(&self, offset: usize) -> (usize, usize) {
        let offset = offset.min(self.text.len());
        let line_idx = match self.line_starts.binary_search(&offset) {
            Ok(i) => i,
            Err(i) => i - 1,
        };
        let line_start = self.line_starts[line_idx];
        let col = self.text[line_start..offset].chars().count();
        (line_idx + 1, col + 1)
    }

    /// Byte offset of a 1-based `(line, column)`. Returns `None` when the line
    /// or column is out of range (column `line_len + 1` points to end of line).
    pub fn offset(&self, line: usize, col: usize) -> Option<usize> {
        if line == 0 || line > self.line_starts.len() || col == 0 {
            return None;
        }
        let line_start = self.line_starts[line - 1];
        let mut chars = self.text[line_start..].char_indices();
        for _ in 0..(col - 1) {
            chars.next()?;
        }
        match chars.next() {
            Some((i, _)) => Some(line_start + i),
            None => {
                let line_end = self.text[line_start..]
                    .find('\n')
                    .map(|i| line_start + i)
                    .unwrap_or(self.text.len());
                Some(line_end)
            }
        }
    }

    pub fn span(&self, start: usize, end: usize) -> Span {
        Span::new(self.id, start as u32, end as u32)
    }

    /// Byte-slice view of a span.
    pub fn slice(&self, span: Span) -> &str {
        &self.text[span.start as usize..span.end as usize]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn single_line() {
        let b = Buffer::new(SourceId(0), "abc".to_string());
        assert_eq!(b.line_count(), 1);
        assert_eq!(b.len(), 3);
        assert_eq!(b.line_col(0), (1, 1));
        assert_eq!(b.line_col(3), (1, 4));
        assert_eq!(b.offset(1, 4), Some(3));
        assert_eq!(b.offset(1, 5), None);
    }

    #[test]
    fn multi_line_roundtrip() {
        let b = Buffer::new(SourceId(0), "a\nbb".to_string());
        assert_eq!(b.line_count(), 2);
        assert_eq!(b.line_col(0), (1, 1));
        assert_eq!(b.line_col(2), (2, 1));
        assert_eq!(b.line_col(4), (2, 3));
        for off in 0..=4 {
            let (l, c) = b.line_col(off);
            assert_eq!(b.offset(l, c), Some(off), "offset {off} -> ({l},{c})");
        }
    }

    #[test]
    fn unicode_column_counts_scalars_not_bytes() {
        // '±' is 2 bytes but 1 scalar value.
        let b = Buffer::new(SourceId(0), "b = 12.5 ±".to_string());
        let m_byte = "b = 12.5 ".len(); // 9
        assert_eq!(b.line_col(m_byte), (1, 10));
        assert_eq!(b.offset(1, 10), Some(m_byte));
    }

    #[test]
    fn trailing_newline_starts_an_empty_line() {
        let b = Buffer::new(SourceId(0), "a\n".to_string());
        assert_eq!(b.line_count(), 2);
        assert_eq!(b.line_col(2), (2, 1));
        assert_eq!(b.offset(2, 1), Some(2));
    }
}

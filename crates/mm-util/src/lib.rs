//! Shared primitives: source identities, spans, and diagnostics.

/// Identifies a source buffer within a document set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct SourceId(pub u32);

/// A half-open byte range `[start, end)` within a source buffer.
///
/// Offsets are byte offsets into the UTF-8 source. This keeps spans cheap and
/// unambiguous for both the lexer and slicing the buffer. Callers that need
/// line/column positions convert through [`crate::Buffer`][mm_text::Buffer].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Span {
    pub source: SourceId,
    pub start: u32,
    pub end: u32,
}

impl Span {
    pub const fn new(source: SourceId, start: u32, end: u32) -> Self {
        Self { source, start, end }
    }

    pub const fn len(self) -> u32 {
        self.end - self.start
    }

    pub const fn is_empty(self) -> bool {
        self.start == self.end
    }

    /// Smallest span that contains both `self` and `other`.
    ///
    /// The two spans must belong to the same source; the caller is responsible
    /// for enforcing this invariant.
    pub const fn join(self, other: Self) -> Self {
        Self {
            source: self.source,
            start: if self.start < other.start {
                self.start
            } else {
                other.start
            },
            end: if self.end > other.end {
                self.end
            } else {
                other.end
            },
        }
    }

    pub const fn contains(self, offset: u32) -> bool {
        self.start <= offset && offset < self.end
    }
}

/// Severity of a diagnostic message.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Severity {
    Error,
    Warning,
    Info,
}

/// A user-facing diagnostic tied to a source span.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: Severity,
    pub message: String,
    pub span: Span,
}

impl Diagnostic {
    pub fn error(message: impl Into<String>, span: Span) -> Self {
        Self {
            severity: Severity::Error,
            message: message.into(),
            span,
        }
    }

    pub fn warning(message: impl Into<String>, span: Span) -> Self {
        Self {
            severity: Severity::Warning,
            message: message.into(),
            span,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn span_len_join_and_contains() {
        let s = SourceId(0);
        let a = Span::new(s, 0, 5);
        let b = Span::new(s, 3, 9);
        assert_eq!(a.len(), 5);
        assert!(!a.is_empty());
        assert!(Span::new(s, 7, 7).is_empty());
        assert_eq!(a.join(b), Span::new(s, 0, 9));
        assert!(a.contains(2));
        assert!(!a.contains(5));
    }

    #[test]
    fn diagnostic_construction() {
        let span = Span::new(SourceId(1), 0, 4);
        let d = Diagnostic::error("bad unit", span);
        assert_eq!(d.severity, Severity::Error);
        assert_eq!(d.span, span);
    }
}

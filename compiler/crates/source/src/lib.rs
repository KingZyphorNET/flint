use std::fmt;

/// Identifies a source file within a compilation session.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SourceId(pub u32);

/// A byte-based source range.
///
/// Ranges are zero-based and half-open: `start..end`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Span {
    pub source: SourceId,
    pub start: usize,
    pub end: usize,
}

impl Span {
    pub fn new(source: SourceId, start: usize, end: usize) -> Self {
        assert!(start <= end, "span start must not exceed span end");
        Self { source, start, end }
    }

    pub fn is_empty(self) -> bool {
        self.start == self.end
    }

    pub fn len(self) -> usize {
        self.end - self.start
    }
}

/// A one-based line and column position.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LineColumn {
    pub line: usize,
    pub column: usize,
}

/// A source file and its precomputed line-start offsets.
#[derive(Debug, Clone)]
pub struct SourceFile {
    id: SourceId,
    name: String,
    text: String,
    line_starts: Vec<usize>,
}

impl SourceFile {
    pub fn new(id: SourceId, name: impl Into<String>, text: impl Into<String>) -> Self {
        let text = text.into();
        let mut line_starts = vec![0];

        for (index, byte) in text.bytes().enumerate() {
            if byte == b'\n' {
                line_starts.push(index + 1);
            }
        }

        Self {
            id,
            name: name.into(),
            text,
            line_starts,
        }
    }

    pub fn id(&self) -> SourceId {
        self.id
    }

    pub fn name(&self) -> &str {
        &self.name
    }

    pub fn text(&self) -> &str {
        &self.text
    }

    pub fn len(&self) -> usize {
        self.text.len()
    }

    pub fn is_empty(&self) -> bool {
        self.text.is_empty()
    }

    pub fn span(&self) -> Span {
        Span::new(self.id, 0, self.text.len())
    }

    pub fn slice(&self, span: Span) -> Option<&str> {
        if span.source != self.id {
            return None;
        }

        self.text.get(span.start..span.end)
    }

    /// Converts a byte offset into a one-based line and column.
    ///
    /// Columns currently count Unicode scalar values, not terminal
    /// display cells or UTF-16 code units.
    pub fn line_column(&self, offset: usize) -> Option<LineColumn> {
        if offset > self.text.len() || !self.text.is_char_boundary(offset) {
            return None;
        }

        let line_index = self
            .line_starts
            .partition_point(|&start| start <= offset)
            .checked_sub(1)?;

        let line_start = self.line_starts[line_index];
        let column = self.text[line_start..offset].chars().count() + 1;

        Some(LineColumn {
            line: line_index + 1,
            column,
        })
    }

    /// Returns a source line without its line-ending characters.
    ///
    /// Line numbers are one-based.
    pub fn line_text(&self, line: usize) -> Option<&str> {
        if line == 0 || line > self.line_starts.len() {
            return None;
        }

        let start = self.line_starts[line - 1];
        let end = self
            .line_starts
            .get(line)
            .copied()
            .unwrap_or(self.text.len());

        let text = self.text.get(start..end)?;
        let text = text.strip_suffix('\n').unwrap_or(text);

        Some(text.strip_suffix('\r').unwrap_or(text))
    }
}

impl fmt::Display for SourceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(text: &str) -> SourceFile {
        SourceFile::new(SourceId(0), "test.flint", text)
    }

    #[test]
    fn creates_full_source_span() {
        let file = source("let value = 42");

        assert_eq!(file.span(), Span::new(SourceId(0), 0, 14));
    }

    #[test]
    fn slices_source_using_byte_spans() {
        let file = source("let value = 42");
        let span = Span::new(SourceId(0), 4, 9);

        assert_eq!(file.slice(span), Some("value"));
    }

    #[test]
    fn rejects_spans_from_another_source() {
        let file = source("hello");
        let span = Span::new(SourceId(1), 0, 5);

        assert_eq!(file.slice(span), None);
    }

    #[test]
    fn calculates_one_based_line_and_column() {
        let file = source("first\nsecond");

        assert_eq!(file.line_column(6), Some(LineColumn { line: 2, column: 1 }));

        assert_eq!(file.line_column(9), Some(LineColumn { line: 2, column: 4 }));
    }

    #[test]
    fn handles_utf8_byte_offsets() {
        let file = source("aéz");

        assert_eq!(file.line_column(3), Some(LineColumn { line: 1, column: 3 }));

        assert_eq!(file.line_column(2), None);
    }

    #[test]
    fn rejects_offsets_outside_source() {
        let file = source("hello");

        assert_eq!(file.line_column(6), None);
    }

    #[test]
    fn handles_empty_source() {
        let file = source("");

        assert!(file.is_empty());

        assert_eq!(file.line_column(0), Some(LineColumn { line: 1, column: 1 }));
    }

    #[test]
    fn handles_crlf_line_endings() {
        let file = source("first\r\nsecond\r\nthird");

        assert_eq!(file.line_text(1), Some("first"));
        assert_eq!(file.line_text(2), Some("second"));
        assert_eq!(file.line_text(3), Some("third"));

        assert_eq!(file.line_column(7), Some(LineColumn { line: 2, column: 1 }));
    }

    #[test]
    fn handles_trailing_newline() {
        let file = source("first\n");

        assert_eq!(file.line_text(1), Some("first"));
        assert_eq!(file.line_text(2), Some(""));
    }
}

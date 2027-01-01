use flint_source::Span;

/// The severity level of a diagnostic.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum DiagnosticSeverity {
    Error,
    Warning,
    Note,
}

/// A secondary source label attached to a diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DiagnosticLabel {
    pub span: Span,
    pub message: String,
}

impl DiagnosticLabel {
    pub fn new(span: Span, message: impl Into<String>) -> Self {
        Self {
            span,
            message: message.into(),
        }
    }
}

/// A structured compiler diagnostic.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Diagnostic {
    pub severity: DiagnosticSeverity,
    pub code: String,
    pub message: String,
    pub primary_span: Span,
    pub labels: Vec<DiagnosticLabel>,
    pub notes: Vec<String>,
}

impl Diagnostic {
    /// Creates an error diagnostic.
    pub fn error(code: impl Into<String>, message: impl Into<String>, primary_span: Span) -> Self {
        Self::new(DiagnosticSeverity::Error, code, message, primary_span)
    }

    /// Creates a warning diagnostic.
    pub fn warning(
        code: impl Into<String>,
        message: impl Into<String>,
        primary_span: Span,
    ) -> Self {
        Self::new(DiagnosticSeverity::Warning, code, message, primary_span)
    }

    /// Creates an informational note diagnostic.
    pub fn note(code: impl Into<String>, message: impl Into<String>, primary_span: Span) -> Self {
        Self::new(DiagnosticSeverity::Note, code, message, primary_span)
    }

    /// Creates a diagnostic with an explicit severity.
    pub fn new(
        severity: DiagnosticSeverity,
        code: impl Into<String>,
        message: impl Into<String>,
        primary_span: Span,
    ) -> Self {
        Self {
            severity,
            code: code.into(),
            message: message.into(),
            primary_span,
            labels: Vec::new(),
            notes: Vec::new(),
        }
    }

    /// Adds a secondary source label.
    pub fn with_label(mut self, span: Span, message: impl Into<String>) -> Self {
        self.labels.push(DiagnosticLabel::new(span, message));
        self
    }

    /// Adds a supplementary note.
    pub fn with_note(mut self, note: impl Into<String>) -> Self {
        self.notes.push(note.into());
        self
    }

    pub fn is_error(&self) -> bool {
        self.severity == DiagnosticSeverity::Error
    }

    pub fn is_warning(&self) -> bool {
        self.severity == DiagnosticSeverity::Warning
    }

    pub fn is_note(&self) -> bool {
        self.severity == DiagnosticSeverity::Note
    }
}

/// Stores diagnostics produced during a compilation operation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct DiagnosticCollection {
    diagnostics: Vec<Diagnostic>,
}

impl DiagnosticCollection {
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a diagnostic to the collection.
    pub fn push(&mut self, diagnostic: Diagnostic) {
        self.diagnostics.push(diagnostic);
    }

    /// Adds multiple diagnostics to the collection.
    pub fn extend(&mut self, diagnostics: impl IntoIterator<Item = Diagnostic>) {
        self.diagnostics.extend(diagnostics);
    }

    /// Returns an iterator over the diagnostics.
    pub fn iter(&self) -> impl Iterator<Item = &Diagnostic> {
        self.diagnostics.iter()
    }

    /// Returns the number of diagnostics.
    pub fn len(&self) -> usize {
        self.diagnostics.len()
    }

    pub fn is_empty(&self) -> bool {
        self.diagnostics.is_empty()
    }

    /// Returns the number of error diagnostics.
    pub fn error_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_error())
            .count()
    }

    /// Returns the number of warning diagnostics.
    pub fn warning_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_warning())
            .count()
    }

    /// Returns the number of note diagnostics.
    pub fn note_count(&self) -> usize {
        self.diagnostics
            .iter()
            .filter(|diagnostic| diagnostic.is_note())
            .count()
    }

    /// Returns true if the collection contains at least one error.
    pub fn has_errors(&self) -> bool {
        self.diagnostics.iter().any(Diagnostic::is_error)
    }

    /// Consumes the collection and returns its diagnostics.
    pub fn into_vec(self) -> Vec<Diagnostic> {
        self.diagnostics
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use flint_source::SourceId;

    fn span(start: usize, end: usize) -> Span {
        Span::new(SourceId(0), start, end)
    }

    #[test]
    fn creates_error_diagnostic() {
        let diagnostic = Diagnostic::error("E0001", "Unexpected token", span(0, 5));

        assert_eq!(diagnostic.severity, DiagnosticSeverity::Error);
        assert_eq!(diagnostic.code, "E0001");
        assert_eq!(diagnostic.message, "Unexpected token");
        assert_eq!(diagnostic.primary_span, span(0, 5));
        assert!(diagnostic.labels.is_empty());
        assert!(diagnostic.notes.is_empty());
        assert!(diagnostic.is_error());
    }

    #[test]
    fn creates_warning_diagnostic() {
        let diagnostic = Diagnostic::warning("W0001", "Unused variable", span(0, 5));

        assert_eq!(diagnostic.severity, DiagnosticSeverity::Warning);
        assert!(diagnostic.is_warning());
        assert!(!diagnostic.is_error());
    }

    #[test]
    fn creates_note_diagnostic() {
        let diagnostic = Diagnostic::note("N0001", "Additional information", span(0, 5));

        assert_eq!(diagnostic.severity, DiagnosticSeverity::Note);
        assert!(diagnostic.is_note());
    }

    #[test]
    fn adds_secondary_labels() {
        let diagnostic = Diagnostic::error("E0002", "Conflicting declarations", span(0, 5))
            .with_label(span(10, 15), "Previous declaration");

        assert_eq!(diagnostic.labels.len(), 1);
        assert_eq!(diagnostic.labels[0].span, span(10, 15));
        assert_eq!(diagnostic.labels[0].message, "Previous declaration");
    }

    #[test]
    fn adds_notes() {
        let diagnostic = Diagnostic::error("E0003", "Unknown variable", span(0, 5))
            .with_note("Check the variable name.");

        assert_eq!(diagnostic.notes.len(), 1);
        assert_eq!(diagnostic.notes[0], "Check the variable name.");
    }

    #[test]
    fn creates_empty_collection() {
        let collection = DiagnosticCollection::new();

        assert!(collection.is_empty());
        assert_eq!(collection.len(), 0);
        assert_eq!(collection.error_count(), 0);
        assert_eq!(collection.warning_count(), 0);
        assert_eq!(collection.note_count(), 0);
        assert!(!collection.has_errors());
    }

    #[test]
    fn stores_diagnostics() {
        let mut collection = DiagnosticCollection::new();

        collection.push(Diagnostic::error("E0001", "Unexpected token", span(0, 1)));

        collection.push(Diagnostic::warning("W0001", "Unused variable", span(2, 3)));

        collection.push(Diagnostic::note(
            "N0001",
            "Additional information",
            span(4, 5),
        ));

        assert_eq!(collection.len(), 3);
        assert_eq!(collection.error_count(), 1);
        assert_eq!(collection.warning_count(), 1);
        assert_eq!(collection.note_count(), 1);
        assert!(collection.has_errors());
    }

    #[test]
    fn extends_collection() {
        let mut collection = DiagnosticCollection::new();

        let diagnostics = vec![
            Diagnostic::error("E0001", "First error", span(0, 1)),
            Diagnostic::warning("W0001", "First warning", span(2, 3)),
        ];

        collection.extend(diagnostics);

        assert_eq!(collection.len(), 2);
        assert_eq!(collection.error_count(), 1);
        assert_eq!(collection.warning_count(), 1);
    }

    #[test]
    fn iterates_over_diagnostics() {
        let mut collection = DiagnosticCollection::new();

        collection.push(Diagnostic::error("E0001", "First error", span(0, 1)));

        collection.push(Diagnostic::error("E0002", "Second error", span(2, 3)));

        let codes: Vec<&str> = collection
            .iter()
            .map(|diagnostic| diagnostic.code.as_str())
            .collect();

        assert_eq!(codes, vec!["E0001", "E0002"]);
    }

    #[test]
    fn converts_collection_into_vector() {
        let mut collection = DiagnosticCollection::new();

        collection.push(Diagnostic::error("E0001", "Unexpected token", span(0, 1)));

        let diagnostics = collection.into_vec();

        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, "E0001");
    }
}

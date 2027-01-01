use flint_diagnostics::{Diagnostic, DiagnosticCollection};
use flint_source::{LineColumn, SourceFile, Span};

/// Every token recognized by the Flint lexer.
///
/// Keyword aliases intentionally share the same token kind.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TokenKind {
    // Special tokens
    Newline,
    Eof,

    // Identifiers and literals
    Identifier,
    IntegerLiteral,
    FloatLiteral,
    StringLiteral,
    CharacterLiteral,
    True,
    False,

    // Keywords
    As,
    Break,
    Const,
    Continue,
    Else,
    End,
    Enum,
    Fn,
    For,
    If,
    In,
    Let,
    Match,
    Module,
    Public,
    Return,
    Struct,
    Type,
    Unsafe,
    Import,
    Var,
    While,

    // Arithmetic operators
    Plus,
    Minus,
    Star,
    Slash,
    Percent,

    // Comparison operators
    EqualEqual,
    BangEqual,
    Less,
    Greater,
    LessEqual,
    GreaterEqual,

    // Logical operators
    AndAnd,
    OrOr,
    Bang,

    // Bitwise operators
    Ampersand,
    Pipe,
    Caret,
    Tilde,
    ShiftLeft,
    ShiftRight,

    // Assignment operators
    Equal,
    PlusEqual,
    MinusEqual,
    StarEqual,
    SlashEqual,
    PercentEqual,
    AmpersandEqual,
    PipeEqual,
    CaretEqual,

    // Other operators
    FatArrow,

    // Punctuation
    LeftParen,
    RightParen,
    LeftBracket,
    RightBracket,
    Comma,
    Colon,
    Dot,
}

/// A token and its location in the original source.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Token {
    pub kind: TokenKind,
    pub span: Span,
    pub line_column: LineColumn,
}

impl Token {
    pub fn new(kind: TokenKind, span: Span, line_column: LineColumn) -> Self {
        Self {
            kind,
            span,
            line_column,
        }
    }

    /// Returns the original source spelling of this token.
    pub fn text<'a>(&self, source: &'a SourceFile) -> Option<&'a str> {
        source.slice(self.span)
    }
}

/// The output of a lexer invocation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LexResult {
    pub tokens: Vec<Token>,
    pub diagnostics: DiagnosticCollection,
}

impl LexResult {
    pub fn has_errors(&self) -> bool {
        self.diagnostics.has_errors()
    }

    pub fn into_parts(self) -> (Vec<Token>, DiagnosticCollection) {
        (self.tokens, self.diagnostics)
    }
}

/// Lexes a Flint source file.
///
/// The returned token list always ends with an EOF token.
pub fn lex(source: &SourceFile) -> LexResult {
    Lexer::new(source).lex()
}

/// The Flint lexer.
///
/// It preserves byte-based source spans and tracks one-based line and
/// column positions while scanning.
pub struct Lexer<'a> {
    source: &'a SourceFile,
    text: &'a str,
    cursor: usize,
    line: usize,
    column: usize,
    parenthesis_depth: usize,
    bracket_depth: usize,
    tokens: Vec<Token>,
    diagnostics: DiagnosticCollection,
}

impl<'a> Lexer<'a> {
    pub fn new(source: &'a SourceFile) -> Self {
        Self {
            source,
            text: source.text(),
            cursor: 0,
            line: 1,
            column: 1,
            parenthesis_depth: 0,
            bracket_depth: 0,
            tokens: Vec::new(),
            diagnostics: DiagnosticCollection::new(),
        }
    }

    /// Performs lexical analysis and returns all tokens and diagnostics.
    pub fn lex(mut self) -> LexResult {
        while self.cursor < self.text.len() {
            match self.peek_byte() {
                Some(b' ' | b'\t' | b'\r') => {
                    self.advance_char();
                }

                Some(b'\n') => {
                    self.consume_newline();
                }

                Some(b'/') if self.starts_with("//#") => {
                    self.lex_comment();
                }

                Some(b'"') => {
                    self.lex_quoted_literal(false);
                }

                Some(b'\'') => {
                    self.lex_quoted_literal(true);
                }

                Some(byte) if byte.is_ascii_digit() => {
                    self.lex_number();
                }

                Some(byte) if is_identifier_start(byte) => {
                    self.lex_identifier();
                }

                Some(_) => {
                    if !self.lex_operator_or_punctuation() {
                        self.lex_unexpected_character();
                    }
                }

                None => break,
            }
        }

        let eof_position = LineColumn {
            line: self.line,
            column: self.column,
        };

        let eof_span = Span::new(self.source.id(), self.cursor, self.cursor);

        self.tokens
            .push(Token::new(TokenKind::Eof, eof_span, eof_position));

        LexResult {
            tokens: self.tokens,
            diagnostics: self.diagnostics,
        }
    }

    fn peek_byte(&self) -> Option<u8> {
        self.text.as_bytes().get(self.cursor).copied()
    }

    fn peek_byte_at(&self, offset: usize) -> Option<u8> {
        self.text.as_bytes().get(self.cursor + offset).copied()
    }

    fn peek_char(&self) -> Option<char> {
        self.text.get(self.cursor..)?.chars().next()
    }

    fn starts_with(&self, value: &str) -> bool {
        self.text[self.cursor..].starts_with(value)
    }

    /// Advances by one Unicode scalar value.
    ///
    /// Newline characters are handled separately by consume_newline.
    fn advance_char(&mut self) -> Option<char> {
        let character = self.peek_char()?;

        self.cursor += character.len_utf8();
        self.column += 1;

        Some(character)
    }

    fn push_token(&mut self, kind: TokenKind, start: usize, line_column: LineColumn) {
        let span = Span::new(self.source.id(), start, self.cursor);

        self.tokens.push(Token::new(kind, span, line_column));
    }

    fn current_position(&self) -> LineColumn {
        LineColumn {
            line: self.line,
            column: self.column,
        }
    }

    fn current_span(&self, start: usize) -> Span {
        Span::new(self.source.id(), start, self.cursor)
    }

    fn push_error(&mut self, code: &'static str, message: &'static str, start: usize) {
        let span = self.current_span(start);

        self.diagnostics
            .push(Diagnostic::error(code, message, span));
    }

    /// Consumes LF or CRLF and emits a newline token when significant.
    fn consume_newline(&mut self) {
        let start = self.cursor;
        let position = self.current_position();

        if self.peek_byte() == Some(b'\r') && self.peek_byte_at(1) == Some(b'\n') {
            self.cursor += 2;
        } else {
            self.cursor += 1;
        }

        self.line += 1;
        self.column = 1;

        if self.is_continuation_context() {
            return;
        }

        self.push_token(TokenKind::Newline, start, position);
    }

    /// Determines whether a physical newline continues the previous line.
    ///
    /// Newlines inside parentheses and square brackets are always
    /// continuation whitespace.
    ///
    /// Outside those delimiters, a newline continues when the previous
    /// token is an operator or a supported separator.
    fn is_continuation_context(&self) -> bool {
        if self.parenthesis_depth > 0 || self.bracket_depth > 0 {
            return true;
        }

        let Some(previous) = self.tokens.last() else {
            return false;
        };

        matches!(
            previous.kind,
            TokenKind::As
                | TokenKind::Plus
                | TokenKind::Minus
                | TokenKind::Star
                | TokenKind::Slash
                | TokenKind::Percent
                | TokenKind::EqualEqual
                | TokenKind::BangEqual
                | TokenKind::Less
                | TokenKind::Greater
                | TokenKind::LessEqual
                | TokenKind::GreaterEqual
                | TokenKind::AndAnd
                | TokenKind::OrOr
                | TokenKind::Bang
                | TokenKind::Ampersand
                | TokenKind::Pipe
                | TokenKind::Caret
                | TokenKind::Tilde
                | TokenKind::ShiftLeft
                | TokenKind::ShiftRight
                | TokenKind::Equal
                | TokenKind::PlusEqual
                | TokenKind::MinusEqual
                | TokenKind::StarEqual
                | TokenKind::SlashEqual
                | TokenKind::PercentEqual
                | TokenKind::AmpersandEqual
                | TokenKind::PipeEqual
                | TokenKind::CaretEqual
                | TokenKind::FatArrow
                | TokenKind::Comma
                | TokenKind::Colon
                | TokenKind::Dot
        )
    }

    /// Discards a single-line or multiline comment.
    ///
    /// Physical newlines inside comments are still processed so statement
    /// boundaries and source positions remain correct.
    fn lex_comment(&mut self) {
        let comment_start = self.cursor;

        self.advance_char();
        self.advance_char();
        self.advance_char();

        while self.cursor < self.text.len() {
            if self.starts_with("#//") {
                self.advance_char();
                self.advance_char();
                self.advance_char();
                return;
            }

            if self.peek_byte() == Some(b'\n') {
                self.consume_newline();
                continue;
            }

            if self.peek_byte() == Some(b'\r') && self.peek_byte_at(1) == Some(b'\n') {
                self.consume_newline();
                continue;
            }

            self.advance_char();
        }

        self.diagnostics.push(Diagnostic::error(
            "E0005",
            "Unterminated comment.",
            Span::new(self.source.id(), comment_start, self.cursor),
        ));
    }

    fn lex_identifier(&mut self) {
        let start = self.cursor;
        let position = self.current_position();

        self.advance_char();

        while let Some(byte) = self.peek_byte() {
            if is_identifier_continue(byte) {
                self.advance_char();
            } else {
                break;
            }
        }

        let text = &self.text[start..self.cursor];
        let kind = keyword_kind(text).unwrap_or(TokenKind::Identifier);

        self.push_token(kind, start, position);
    }

    fn lex_number(&mut self) {
        let start = self.cursor;
        let position = self.current_position();
        let mut malformed = false;
        let mut is_float = false;

        if self.starts_with("0x") || self.starts_with("0X") {
            self.advance_char();
            self.advance_char();

            let (digit_count, valid_separators) = self.scan_digit_sequence(16);

            malformed |= digit_count == 0;
            malformed |= !valid_separators;

            if self.peek_byte().is_some_and(is_identifier_continue) {
                malformed = true;
                self.consume_identifier_tail();
            }
        } else if self.starts_with("0b") || self.starts_with("0B") {
            self.advance_char();
            self.advance_char();

            let (digit_count, valid_separators) = self.scan_digit_sequence(2);

            malformed |= digit_count == 0;
            malformed |= !valid_separators;

            if self.peek_byte().is_some_and(is_identifier_continue) {
                malformed = true;
                self.consume_identifier_tail();
            }
        } else {
            let (_, valid_separators) = self.scan_digit_sequence(10);
            malformed |= !valid_separators;

            if self.peek_byte() == Some(b'.')
                && self
                    .peek_byte_at(1)
                    .is_some_and(|byte| byte.is_ascii_digit())
            {
                is_float = true;
                self.advance_char();

                let (_, valid_separators) = self.scan_digit_sequence(10);

                malformed |= !valid_separators;
            }

            if matches!(self.peek_byte(), Some(b'e' | b'E')) {
                is_float = true;
                self.advance_char();

                if matches!(self.peek_byte(), Some(b'+' | b'-')) {
                    self.advance_char();
                }

                let (digit_count, valid_separators) = self.scan_digit_sequence(10);

                malformed |= digit_count == 0;
                malformed |= !valid_separators;
            }
        }

        if malformed {
            self.push_error("E0004", "Malformed numeric literal.", start);
        }

        let kind = if is_float {
            TokenKind::FloatLiteral
        } else {
            TokenKind::IntegerLiteral
        };

        self.push_token(kind, start, position);
    }

    /// Consumes a digit sequence with optional underscore separators.
    ///
    /// Returns the number of actual digits and whether separators were
    /// positioned correctly.
    fn scan_digit_sequence(&mut self, radix: u32) -> (usize, bool) {
        let mut digit_count = 0;
        let mut valid_separators = true;
        let mut previous_was_digit = false;

        while let Some(byte) = self.peek_byte() {
            if byte == b'_' {
                let next_is_digit = self
                    .peek_byte_at(1)
                    .and_then(|next| char::from(next).to_digit(radix))
                    .is_some();

                if !previous_was_digit || !next_is_digit {
                    valid_separators = false;
                }

                self.advance_char();
                previous_was_digit = false;
                continue;
            }

            if char::from(byte).to_digit(radix).is_none() {
                break;
            }

            self.advance_char();
            digit_count += 1;
            previous_was_digit = true;
        }

        (digit_count, valid_separators)
    }

    fn consume_identifier_tail(&mut self) {
        while self.peek_byte().is_some_and(is_identifier_continue) {
            self.advance_char();
        }
    }

    /// Scans a string or character literal.
    ///
    /// Invalid literals still produce a token so the parser can continue
    /// and report additional errors.
    fn lex_quoted_literal(&mut self, is_character: bool) {
        let start = self.cursor;
        let position = self.current_position();
        let quote = if is_character { '\'' } else { '"' };

        self.advance_char();

        let mut terminated = false;
        let mut decoded_characters = 0usize;

        while self.cursor < self.text.len() {
            let Some(character) = self.peek_char() else {
                break;
            };

            if character == quote {
                self.advance_char();
                terminated = true;
                break;
            }

            if character == '\n' || (character == '\r' && self.peek_byte_at(1) == Some(b'\n')) {
                break;
            }

            if character == '\\' {
                let escape_start = self.cursor;

                if self.scan_escape().is_some() {
                    decoded_characters += 1;
                } else {
                    self.push_error("E0007", "Invalid escape sequence in literal.", escape_start);
                }

                continue;
            }

            self.advance_char();
            decoded_characters += 1;
        }

        if !terminated {
            let message = if is_character {
                "Unterminated character literal."
            } else {
                "Unterminated string literal."
            };

            let code = if is_character { "E0003" } else { "E0002" };

            self.push_error(code, message, start);
        }

        if is_character && decoded_characters != 1 {
            self.push_error(
                "E0003",
                "A character literal must contain exactly one character.",
                start,
            );
        }

        let kind = if is_character {
            TokenKind::CharacterLiteral
        } else {
            TokenKind::StringLiteral
        };

        self.push_token(kind, start, position);
    }

    /// Consumes an escape sequence and returns its decoded character.
    ///
    /// Only the escape sequences listed in the syntax specification
    /// are accepted.
    fn scan_escape(&mut self) -> Option<char> {
        if self.peek_byte() != Some(b'\\') {
            return None;
        }

        self.advance_char();

        let escaped = self.peek_char()?;
        self.advance_char();

        match escaped {
            'n' => Some('\n'),
            'r' => Some('\r'),
            't' => Some('\t'),
            '\\' => Some('\\'),
            '"' => Some('"'),
            '0' => Some('\0'),
            'u' => self.scan_unicode_escape(),
            _ => None,
        }
    }

    fn scan_unicode_escape(&mut self) -> Option<char> {
        if self.peek_byte() != Some(b'{') {
            return None;
        }

        self.advance_char();

        let mut digits = String::new();

        while let Some(byte) = self.peek_byte() {
            if byte == b'}' {
                self.advance_char();
                break;
            }

            if !byte.is_ascii_hexdigit() {
                while let Some(next) = self.peek_byte() {
                    if next == b'}' {
                        self.advance_char();
                        break;
                    }

                    if next == b'\n' {
                        break;
                    }

                    self.advance_char();
                }

                return None;
            }

            digits.push(byte as char);
            self.advance_char();
        }

        if digits.is_empty() || digits.len() > 6 {
            return None;
        }

        let value = u32::from_str_radix(&digits, 16).ok()?;

        char::from_u32(value)
    }

    /// Recognizes operators and punctuation using longest match.
    fn lex_operator_or_punctuation(&mut self) -> bool {
        let start = self.cursor;
        let position = self.current_position();

        const OPERATORS: &[(&str, TokenKind)] = &[
            ("==", TokenKind::EqualEqual),
            ("!=", TokenKind::BangEqual),
            ("<=", TokenKind::LessEqual),
            (">=", TokenKind::GreaterEqual),
            ("&&", TokenKind::AndAnd),
            ("||", TokenKind::OrOr),
            ("<<", TokenKind::ShiftLeft),
            (">>", TokenKind::ShiftRight),
            ("+=", TokenKind::PlusEqual),
            ("-=", TokenKind::MinusEqual),
            ("*=", TokenKind::StarEqual),
            ("/=", TokenKind::SlashEqual),
            ("%=", TokenKind::PercentEqual),
            ("&=", TokenKind::AmpersandEqual),
            ("|=", TokenKind::PipeEqual),
            ("^=", TokenKind::CaretEqual),
            ("=>", TokenKind::FatArrow),
        ];

        for (spelling, kind) in OPERATORS {
            if self.starts_with(spelling) {
                for _ in spelling.chars() {
                    self.advance_char();
                }

                self.push_token(*kind, start, position);
                return true;
            }
        }

        let Some(byte) = self.peek_byte() else {
            return false;
        };

        let kind = match byte {
            b'+' => TokenKind::Plus,
            b'-' => TokenKind::Minus,
            b'*' => TokenKind::Star,
            b'/' => TokenKind::Slash,
            b'%' => TokenKind::Percent,
            b'<' => TokenKind::Less,
            b'>' => TokenKind::Greater,
            b'!' => TokenKind::Bang,
            b'&' => TokenKind::Ampersand,
            b'|' => TokenKind::Pipe,
            b'^' => TokenKind::Caret,
            b'~' => TokenKind::Tilde,
            b'=' => TokenKind::Equal,
            b'(' => TokenKind::LeftParen,
            b')' => TokenKind::RightParen,
            b'[' => TokenKind::LeftBracket,
            b']' => TokenKind::RightBracket,
            b',' => TokenKind::Comma,
            b':' => TokenKind::Colon,
            b'.' => TokenKind::Dot,
            _ => return false,
        };

        self.advance_char();

        match kind {
            TokenKind::LeftParen => {
                self.parenthesis_depth += 1;
            }
            TokenKind::RightParen => {
                self.parenthesis_depth = self.parenthesis_depth.saturating_sub(1);
            }
            TokenKind::LeftBracket => {
                self.bracket_depth += 1;
            }
            TokenKind::RightBracket => {
                self.bracket_depth = self.bracket_depth.saturating_sub(1);
            }
            _ => {}
        }

        self.push_token(kind, start, position);
        true
    }

    fn lex_unexpected_character(&mut self) {
        let start = self.cursor;
        let character = self.advance_char().unwrap_or('\0');

        let span = Span::new(self.source.id(), start, self.cursor);

        self.diagnostics.push(
            Diagnostic::error(
                "E0006",
                format!("Unexpected character '{character}'."),
                span,
            )
            .with_note("This character is not part of the current Flint syntax."),
        );
    }
}

fn is_identifier_start(byte: u8) -> bool {
    byte.is_ascii_alphabetic() || byte == b'_'
}

fn is_identifier_continue(byte: u8) -> bool {
    byte.is_ascii_alphanumeric() || byte == b'_'
}

/// Maps reserved keyword spellings to their normalized token kinds.
fn keyword_kind(text: &str) -> Option<TokenKind> {
    Some(match text {
        "as" => TokenKind::As,
        "break" => TokenKind::Break,
        "const" | "constant" => TokenKind::Const,
        "continue" => TokenKind::Continue,
        "else" => TokenKind::Else,
        "end" => TokenKind::End,
        "enum" => TokenKind::Enum,
        "false" => TokenKind::False,
        "fn" | "function" => TokenKind::Fn,
        "for" => TokenKind::For,
        "if" => TokenKind::If,
        "in" => TokenKind::In,
        "let" => TokenKind::Let,
        "match" => TokenKind::Match,
        "mod" | "module" => TokenKind::Module,
        "pub" | "public" => TokenKind::Public,
        "ret" | "return" => TokenKind::Return,
        "struct" => TokenKind::Struct,
        "true" => TokenKind::True,
        "type" => TokenKind::Type,
        "unsafe" => TokenKind::Unsafe,
        "use" | "import" => TokenKind::Import,
        "var" => TokenKind::Var,
        "while" => TokenKind::While,
        _ => return None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use flint_source::SourceId;

    fn source(text: &str) -> SourceFile {
        SourceFile::new(SourceId(0), "test.flint", text)
    }

    fn kinds(text: &str) -> Vec<TokenKind> {
        lex(&source(text))
            .tokens
            .into_iter()
            .map(|token| token.kind)
            .collect()
    }

    #[test]
    fn lexes_identifiers() {
        assert_eq!(
            kinds("player player_score MAX_CONNECTIONS userID _internal_value"),
            vec![
                TokenKind::Identifier,
                TokenKind::Identifier,
                TokenKind::Identifier,
                TokenKind::Identifier,
                TokenKind::Identifier,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn identifiers_are_case_sensitive() {
        let result = lex(&source("player Player PLAYER"));

        assert!(
            result.tokens.iter().all(|token| {
                token.kind == TokenKind::Identifier || token.kind == TokenKind::Eof
            })
        );
    }

    #[test]
    fn recognizes_keyword_aliases() {
        assert_eq!(
            kinds("fn function mod module use import ret return const constant pub public"),
            vec![
                TokenKind::Fn,
                TokenKind::Fn,
                TokenKind::Module,
                TokenKind::Module,
                TokenKind::Import,
                TokenKind::Import,
                TokenKind::Return,
                TokenKind::Return,
                TokenKind::Const,
                TokenKind::Const,
                TokenKind::Public,
                TokenKind::Public,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn recognizes_boolean_literals() {
        assert_eq!(
            kinds("true false"),
            vec![TokenKind::True, TokenKind::False, TokenKind::Eof]
        );
    }

    #[test]
    fn lexes_integer_literals() {
        assert_eq!(
            kinds("1000 0xFF 0b1010 1_000_000"),
            vec![
                TokenKind::IntegerLiteral,
                TokenKind::IntegerLiteral,
                TokenKind::IntegerLiteral,
                TokenKind::IntegerLiteral,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn lexes_floating_point_literals() {
        assert_eq!(
            kinds("3.14159 1.25e-4 1.0E+3"),
            vec![
                TokenKind::FloatLiteral,
                TokenKind::FloatLiteral,
                TokenKind::FloatLiteral,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn reports_malformed_numbers() {
        let result = lex(&source("0x 0b102 1__2 1e+"));

        assert_eq!(result.diagnostics.error_count(), 4);
        assert!(result.has_errors());
    }

    #[test]
    fn lexes_strings_and_characters() {
        let result = lex(&source(r#""Hello, Flint!" 'A' '\n' "\u{1F600}""#));

        assert_eq!(
            result
                .tokens
                .iter()
                .map(|token| token.kind)
                .collect::<Vec<_>>(),
            vec![
                TokenKind::StringLiteral,
                TokenKind::CharacterLiteral,
                TokenKind::CharacterLiteral,
                TokenKind::StringLiteral,
                TokenKind::Eof,
            ]
        );

        assert!(!result.has_errors());
    }

    #[test]
    fn rejects_invalid_character_literal_length() {
        let result = lex(&source("'AB'"));

        assert!(result.has_errors());
        assert_eq!(result.diagnostics.error_count(), 1);
    }

    #[test]
    fn rejects_invalid_escape_sequences() {
        let result = lex(&source(r#""invalid\q""#));

        assert!(result.has_errors());
        assert_eq!(result.diagnostics.error_count(), 1);
    }

    #[test]
    fn recognizes_longest_operator_matches() {
        assert_eq!(
            kinds("== != <= >= && || << >> += -= *= /= %= &= |= ^= =>"),
            vec![
                TokenKind::EqualEqual,
                TokenKind::BangEqual,
                TokenKind::LessEqual,
                TokenKind::GreaterEqual,
                TokenKind::AndAnd,
                TokenKind::OrOr,
                TokenKind::ShiftLeft,
                TokenKind::ShiftRight,
                TokenKind::PlusEqual,
                TokenKind::MinusEqual,
                TokenKind::StarEqual,
                TokenKind::SlashEqual,
                TokenKind::PercentEqual,
                TokenKind::AmpersandEqual,
                TokenKind::PipeEqual,
                TokenKind::CaretEqual,
                TokenKind::FatArrow,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn recognizes_single_character_operators() {
        assert_eq!(
            kinds("+ - * / % < > ! & | ^ ~ ="),
            vec![
                TokenKind::Plus,
                TokenKind::Minus,
                TokenKind::Star,
                TokenKind::Slash,
                TokenKind::Percent,
                TokenKind::Less,
                TokenKind::Greater,
                TokenKind::Bang,
                TokenKind::Ampersand,
                TokenKind::Pipe,
                TokenKind::Caret,
                TokenKind::Tilde,
                TokenKind::Equal,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn recognizes_punctuation() {
        assert_eq!(
            kinds("( ) [ ] , : ."),
            vec![
                TokenKind::LeftParen,
                TokenKind::RightParen,
                TokenKind::LeftBracket,
                TokenKind::RightBracket,
                TokenKind::Comma,
                TokenKind::Colon,
                TokenKind::Dot,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn emits_significant_newlines() {
        assert_eq!(
            kinds("let value = 10\nvar count = 20"),
            vec![
                TokenKind::Let,
                TokenKind::Identifier,
                TokenKind::Equal,
                TokenKind::IntegerLiteral,
                TokenKind::Newline,
                TokenKind::Var,
                TokenKind::Identifier,
                TokenKind::Equal,
                TokenKind::IntegerLiteral,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn suppresses_newlines_inside_parentheses() {
        assert_eq!(
            kinds("calculate(\n first,\n second\n)"),
            vec![
                TokenKind::Identifier,
                TokenKind::LeftParen,
                TokenKind::Identifier,
                TokenKind::Comma,
                TokenKind::Identifier,
                TokenKind::RightParen,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn suppresses_newlines_inside_square_brackets() {
        assert_eq!(
            kinds("[\n 10,\n 20\n]"),
            vec![
                TokenKind::LeftBracket,
                TokenKind::IntegerLiteral,
                TokenKind::Comma,
                TokenKind::IntegerLiteral,
                TokenKind::RightBracket,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn continues_after_trailing_operators() {
        assert_eq!(
            kinds("let result = first +\n second"),
            vec![
                TokenKind::Let,
                TokenKind::Identifier,
                TokenKind::Equal,
                TokenKind::Identifier,
                TokenKind::Plus,
                TokenKind::Identifier,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn continues_after_trailing_separators() {
        assert_eq!(
            kinds("call(first,\n second)"),
            vec![
                TokenKind::Identifier,
                TokenKind::LeftParen,
                TokenKind::Identifier,
                TokenKind::Comma,
                TokenKind::Identifier,
                TokenKind::RightParen,
                TokenKind::Eof,
            ]
        );
    }

    #[test]
    fn recognizes_crlf_newlines() {
        let result = lex(&source("first\r\nsecond"));

        assert_eq!(result.tokens[1].kind, TokenKind::Newline);
        assert_eq!(
            result.tokens[2].line_column,
            LineColumn { line: 2, column: 1 }
        );
    }

    #[test]
    fn preserves_newlines_inside_comments() {
        let result = lex(&source(
            "let first = 1\n//# comment\ncontinued #//\nlet second = 2",
        ));

        let newline_count = result
            .tokens
            .iter()
            .filter(|token| token.kind == TokenKind::Newline)
            .count();

        assert_eq!(newline_count, 3);
    }

    #[test]
    fn ignores_comment_contents() {
        let result = lex(&source("let value = 10 //# comment contents #//"));

        assert_eq!(
            result
                .tokens
                .iter()
                .map(|token| token.kind)
                .collect::<Vec<_>>(),
            vec![
                TokenKind::Let,
                TokenKind::Identifier,
                TokenKind::Equal,
                TokenKind::IntegerLiteral,
                TokenKind::Eof,
            ]
        );

        assert!(!result.has_errors());
    }

    #[test]
    fn reports_unterminated_comments() {
        let result = lex(&source("//# never closed"));

        assert!(result.has_errors());
        assert_eq!(result.diagnostics.error_count(), 1);
    }

    #[test]
    fn reports_unterminated_strings() {
        let result = lex(&source(r#""never closed"#));

        assert!(result.has_errors());
        assert_eq!(result.diagnostics.error_count(), 1);
    }

    #[test]
    fn reports_unexpected_characters() {
        let result = lex(&source("let value = 10;"));

        assert!(result.has_errors());
        assert_eq!(result.diagnostics.error_count(), 1);
    }

    #[test]
    fn tracks_token_spans() {
        let file = source("let value = 42");
        let result = lex(&file);

        let value_token = result
            .tokens
            .iter()
            .find(|token| token.kind == TokenKind::Identifier)
            .unwrap();

        assert_eq!(value_token.text(&file), Some("value"));
        assert_eq!(value_token.span.start, 4);
        assert_eq!(value_token.span.end, 9);
        assert_eq!(value_token.line_column, LineColumn { line: 1, column: 5 });
    }

    #[test]
    fn tracks_unicode_columns_inside_literals() {
        let file = source("let text = \"é\"");

        let result = lex(&file);

        let string_token = result
            .tokens
            .iter()
            .find(|token| token.kind == TokenKind::StringLiteral)
            .unwrap();

        assert_eq!(
            string_token.line_column,
            LineColumn {
                line: 1,
                column: 12
            }
        );

        assert_eq!(string_token.text(&file), Some("\"é\""));
    }

    #[test]
    fn always_emits_eof() {
        let result = lex(&source(""));

        assert_eq!(result.tokens.len(), 1);
        assert_eq!(result.tokens[0].kind, TokenKind::Eof);
        assert_eq!(
            result.tokens[0].line_column,
            LineColumn { line: 1, column: 1 }
        );
    }

    #[test]
    fn does_not_emit_a_synthetic_newline_at_eof() {
        let result = lex(&source("let value = 10"));

        assert_eq!(result.tokens.last().unwrap().kind, TokenKind::Eof);

        assert_eq!(
            result
                .tokens
                .iter()
                .filter(|token| token.kind == TokenKind::Newline)
                .count(),
            0
        );
    }
}

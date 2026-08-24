use crate::{
    diagnostic::Diagnostic,
    syntax::{SourceFile, SourceSpan, Token, TokenKind},
};

/// Lexes a Wex source file into tokens with stable source spans.
pub fn lex_source(source: &SourceFile) -> Result<Vec<Token>, Diagnostic> {
    Lexer::new(source).lex()
}

// Stateful lexer over a single source file.
struct Lexer<'a> {
    // Source file used for span ids.
    source: &'a SourceFile,
    // Raw UTF-8 source text.
    input: &'a str,
    // Current byte offset.
    pos: usize,
    // Tokens accumulated during lexing.
    tokens: Vec<Token>,
}

// Lexer cursor and token construction operations.
impl<'a> Lexer<'a> {
    // Creates a lexer at the start of a source file.
    fn new(source: &'a SourceFile) -> Self {
        Self {
            source,
            input: source.text(),
            pos: 0,
            tokens: Vec::new(),
        }
    }

    // Runs the full tokenization loop.
    fn lex(mut self) -> Result<Vec<Token>, Diagnostic> {
        while let Some(ch) = self.peek_char() {
            match ch {
                c if c.is_whitespace() => {
                    self.advance_char();
                }
                '/' if self.peek_next_char() == Some('/') => {
                    self.skip_line_comment();
                }
                '/' => {
                    self.push_single(TokenKind::Slash);
                }
                '@' => self.push_single(TokenKind::At),
                '#' => self.push_single(TokenKind::Hash),
                '{' => self.push_single(TokenKind::LeftBrace),
                '}' => self.push_single(TokenKind::RightBrace),
                '(' => self.push_single(TokenKind::LeftParen),
                ')' => self.push_single(TokenKind::RightParen),
                '[' => self.push_single(TokenKind::LeftBracket),
                ']' => self.push_single(TokenKind::RightBracket),
                ':' => self.push_single(TokenKind::Colon),
                ',' => self.push_single(TokenKind::Comma),
                '.' => self.push_single(TokenKind::Dot),
                ';' => self.push_single(TokenKind::Semicolon),
                '+' if self.peek_next_char() == Some('=') => {
                    self.push_two(TokenKind::PlusEqual);
                }
                '+' => self.push_single(TokenKind::Plus),
                '-' if self.peek_next_char() == Some('>') => {
                    self.push_two(TokenKind::ThinArrow);
                }
                '!' => self.push_single(TokenKind::Bang),
                '<' => self.push_single(TokenKind::Less),
                '>' => self.push_single(TokenKind::Greater),
                '=' if self.peek_next_char() == Some('=') => {
                    self.push_two(TokenKind::EqualEqual);
                }
                '=' if self.peek_next_char() == Some('>') => {
                    self.push_two(TokenKind::Arrow);
                }
                '=' => self.push_single(TokenKind::Equal),
                '"' => self.lex_string()?,
                c if c.is_ascii_digit() => self.lex_int(),
                c if is_identifier_start(c) => self.lex_identifier(),
                other => {
                    let start = self.pos;
                    self.advance_char();
                    return Err(Diagnostic::unknown_token(self.span(start, self.pos), other));
                }
            }
        }

        Ok(self.tokens)
    }

    // Returns the current character without advancing.
    fn peek_char(&self) -> Option<char> {
        self.input[self.pos..].chars().next()
    }

    // Returns the next character after the current one without advancing.
    fn peek_next_char(&self) -> Option<char> {
        let mut chars = self.input[self.pos..].chars();
        chars.next()?;
        chars.next()
    }

    // Advances over one UTF-8 character.
    fn advance_char(&mut self) -> Option<char> {
        let ch = self.peek_char()?;
        self.pos += ch.len_utf8();
        Some(ch)
    }

    // Emits a one-character token.
    fn push_single(&mut self, kind: TokenKind) {
        let start = self.pos;
        self.advance_char();
        self.push(kind, start, self.pos);
    }

    // Emits a two-character token.
    fn push_two(&mut self, kind: TokenKind) {
        let start = self.pos;
        self.advance_char();
        self.advance_char();
        self.push(kind, start, self.pos);
    }

    // Emits a token from a byte range.
    fn push(&mut self, kind: TokenKind, start: usize, end: usize) {
        let lexeme = &self.input[start..end];
        self.tokens
            .push(Token::new(kind, lexeme, self.span(start, end)));
    }

    // Skips a `//` comment through the following newline.
    fn skip_line_comment(&mut self) {
        while let Some(ch) = self.peek_char() {
            self.advance_char();
            if ch == '\n' {
                break;
            }
        }
    }

    // Lexes a double-quoted string literal.
    fn lex_string(&mut self) -> Result<(), Diagnostic> {
        let start = self.pos;
        self.advance_char();

        while let Some(ch) = self.peek_char() {
            self.advance_char();
            if ch == '"' {
                self.push(TokenKind::String, start, self.pos);
                return Ok(());
            }
        }

        Err(Diagnostic::unterminated_string(self.span(start, self.pos)))
    }

    // Lexes a base-10 integer literal.
    fn lex_int(&mut self) {
        let start = self.pos;
        while matches!(self.peek_char(), Some(ch) if ch.is_ascii_digit()) {
            self.advance_char();
        }
        self.push(TokenKind::Int, start, self.pos);
    }

    // Lexes an identifier or keyword token.
    fn lex_identifier(&mut self) {
        let start = self.pos;
        while matches!(self.peek_char(), Some(ch) if is_identifier_continue(ch)) {
            self.advance_char();
        }

        let text = &self.input[start..self.pos];
        let kind = keyword_kind(text).unwrap_or(TokenKind::Identifier);
        self.push(kind, start, self.pos);
    }

    // Builds a source span for a byte range in this source file.
    fn span(&self, start: usize, end: usize) -> SourceSpan {
        SourceSpan::new(self.source.id(), start, end)
    }
}

// Returns whether a character can start a Wex identifier.
fn is_identifier_start(ch: char) -> bool {
    ch == '_' || ch.is_ascii_alphabetic()
}

// Returns whether a character can continue a Wex identifier.
fn is_identifier_continue(ch: char) -> bool {
    is_identifier_start(ch) || ch.is_ascii_digit() || ch == '-'
}

// Maps reserved words to keyword token kinds.
fn keyword_kind(text: &str) -> Option<TokenKind> {
    Some(match text {
        "type" => TokenKind::KeywordType,
        "import" => TokenKind::KeywordImport,
        "icons" => TokenKind::KeywordIcons,
        "from" => TokenKind::KeywordFrom,
        "seo" => TokenKind::KeywordSeo,
        "fixture" => TokenKind::KeywordFixture,
        "state" => TokenKind::KeywordState,
        "page" => TokenKind::KeywordPage,
        "client" => TokenKind::KeywordClient,
        "component" => TokenKind::KeywordComponent,
        "view" => TokenKind::KeywordView,
        "style" => TokenKind::KeywordStyle,
        "scoped" => TokenKind::KeywordScoped,
        "if" => TokenKind::KeywordIf,
        "else" => TokenKind::KeywordElse,
        "for" => TokenKind::KeywordFor,
        "in" => TokenKind::KeywordIn,
        "key" => TokenKind::KeywordKey,
        "match" => TokenKind::KeywordMatch,
        "Some" => TokenKind::KeywordSome,
        "None" => TokenKind::KeywordNone,
        "fragment" => TokenKind::KeywordFragment,
        "text" => TokenKind::KeywordText,
        "when" => TokenKind::KeywordWhen,
        _ => return None,
    })
}

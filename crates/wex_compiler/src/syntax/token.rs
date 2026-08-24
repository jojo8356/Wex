use super::SourceSpan;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Token emitted by the Wex lexer.
pub struct Token {
    /// Token kind.
    pub kind: TokenKind,
    /// Source lexeme for the token.
    pub lexeme: String,
    /// Source span for the token.
    pub span: SourceSpan,
}

// Token constructors.
impl Token {
    /// Creates a token from kind, lexeme, and span.
    pub fn new(kind: TokenKind, lexeme: impl Into<String>, span: SourceSpan) -> Self {
        Self {
            kind,
            lexeme: lexeme.into(),
            span,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Lexical token kinds recognized by Wex.
pub enum TokenKind {
    /// User identifier.
    Identifier,
    /// `import` keyword.
    KeywordImport,
    /// `icons` keyword.
    KeywordIcons,
    /// `from` keyword.
    KeywordFrom,
    /// `seo` keyword.
    KeywordSeo,
    /// `fixture` keyword.
    KeywordFixture,
    /// `state` keyword.
    KeywordState,
    /// `page` keyword.
    KeywordPage,
    /// `type` keyword.
    KeywordType,
    /// `client` keyword.
    KeywordClient,
    /// `component` keyword.
    KeywordComponent,
    /// `view` keyword.
    KeywordView,
    /// `style` keyword.
    KeywordStyle,
    /// `scoped` keyword.
    KeywordScoped,
    /// `if` keyword.
    KeywordIf,
    /// `else` keyword.
    KeywordElse,
    /// `for` keyword.
    KeywordFor,
    /// `in` keyword.
    KeywordIn,
    /// `key` keyword.
    KeywordKey,
    /// `match` keyword.
    KeywordMatch,
    /// `Some` keyword.
    KeywordSome,
    /// `None` keyword.
    KeywordNone,
    /// `fragment` keyword.
    KeywordFragment,
    /// `text` keyword.
    KeywordText,
    /// `when` keyword.
    KeywordWhen,
    /// String literal.
    String,
    /// Integer literal.
    Int,
    /// `{`.
    LeftBrace,
    /// `}`.
    RightBrace,
    /// `(`.
    LeftParen,
    /// `)`.
    RightParen,
    /// `[`.
    LeftBracket,
    /// `]`.
    RightBracket,
    /// `:`.
    Colon,
    /// `,`.
    Comma,
    /// `.`.
    Dot,
    /// `;`.
    Semicolon,
    /// `=`.
    Equal,
    /// `==`.
    EqualEqual,
    /// `+`.
    Plus,
    /// `+=`.
    PlusEqual,
    /// `!`.
    Bang,
    /// `<`.
    Less,
    /// `>`.
    Greater,
    /// `=>`.
    Arrow,
    /// `->`.
    ThinArrow,
    /// `/`.
    Slash,
    /// `@`.
    At,
    /// `#`.
    Hash,
}

/// Emits tokens as compact JSON for inspection.
pub fn emit_tokens_json(tokens: &[Token]) -> String {
    let mut json = String::new();
    json.push('{');
    json.push_str(r#""tokens":["#);
    for (index, token) in tokens.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "kind", token_kind_name(&token.kind));
        comma(&mut json);
        field_str(&mut json, "lexeme", &token.lexeme);
        comma(&mut json);
        field_u32(&mut json, "span_start", token.span.start as u32);
        comma(&mut json);
        field_u32(&mut json, "span_end", token.span.end as u32);
        json.push('}');
    }
    json.push_str("]}");
    json
}

// Converts a token kind to a stable artifact string.
fn token_kind_name(kind: &TokenKind) -> &'static str {
    match kind {
        TokenKind::Identifier => "identifier",
        TokenKind::KeywordImport => "keyword_import",
        TokenKind::KeywordIcons => "keyword_icons",
        TokenKind::KeywordFrom => "keyword_from",
        TokenKind::KeywordSeo => "keyword_seo",
        TokenKind::KeywordFixture => "keyword_fixture",
        TokenKind::KeywordState => "keyword_state",
        TokenKind::KeywordPage => "keyword_page",
        TokenKind::KeywordType => "keyword_type",
        TokenKind::KeywordClient => "keyword_client",
        TokenKind::KeywordComponent => "keyword_component",
        TokenKind::KeywordView => "keyword_view",
        TokenKind::KeywordStyle => "keyword_style",
        TokenKind::KeywordScoped => "keyword_scoped",
        TokenKind::KeywordIf => "keyword_if",
        TokenKind::KeywordElse => "keyword_else",
        TokenKind::KeywordFor => "keyword_for",
        TokenKind::KeywordIn => "keyword_in",
        TokenKind::KeywordKey => "keyword_key",
        TokenKind::KeywordMatch => "keyword_match",
        TokenKind::KeywordSome => "keyword_some",
        TokenKind::KeywordNone => "keyword_none",
        TokenKind::KeywordFragment => "keyword_fragment",
        TokenKind::KeywordText => "keyword_text",
        TokenKind::KeywordWhen => "keyword_when",
        TokenKind::String => "string",
        TokenKind::Int => "int",
        TokenKind::LeftBrace => "left_brace",
        TokenKind::RightBrace => "right_brace",
        TokenKind::LeftParen => "left_paren",
        TokenKind::RightParen => "right_paren",
        TokenKind::LeftBracket => "left_bracket",
        TokenKind::RightBracket => "right_bracket",
        TokenKind::Colon => "colon",
        TokenKind::Comma => "comma",
        TokenKind::Dot => "dot",
        TokenKind::Semicolon => "semicolon",
        TokenKind::Equal => "equal",
        TokenKind::EqualEqual => "equal_equal",
        TokenKind::Plus => "plus",
        TokenKind::PlusEqual => "plus_equal",
        TokenKind::Bang => "bang",
        TokenKind::Less => "less",
        TokenKind::Greater => "greater",
        TokenKind::Arrow => "arrow",
        TokenKind::ThinArrow => "thin_arrow",
        TokenKind::Slash => "slash",
        TokenKind::At => "at",
        TokenKind::Hash => "hash",
    }
}

// Appends a JSON string field name and escaped string value.
fn field_str(json: &mut String, name: &str, value: &str) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    string_value(json, value);
}

// Appends a JSON numeric field name and value.
fn field_u32(json: &mut String, name: &str, value: u32) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(&value.to_string());
}

// Appends a JSON string value with minimal escaping.
fn string_value(json: &mut String, value: &str) {
    json.push('"');
    for ch in value.chars() {
        match ch {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            '\n' => json.push_str("\\n"),
            '\r' => json.push_str("\\r"),
            '\t' => json.push_str("\\t"),
            _ => json.push(ch),
        }
    }
    json.push('"');
}

// Appends the separator used between JSON fields and array entries.
fn comma(json: &mut String) {
    json.push(',');
}

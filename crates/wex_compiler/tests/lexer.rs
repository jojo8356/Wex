use wex_compiler::{emit_tokens_json, lex_source, DiagnosticCode, SourceFile, TokenKind};

// Test scenario: lexes_product_card_tokens_with_stable_spans.
#[test]
// Test helper: lexes_product_card_tokens_with_stable_spans.
fn lexes_product_card_tokens_with_stable_spans() {
    let source = SourceFile::new("ProductCard.wex", "type Product = { id: ProductId }\n");
    let tokens = lex_source(&source).expect("source should lex");

    let kinds: Vec<_> = tokens.iter().map(|token| token.kind.clone()).collect();
    assert_eq!(
        kinds,
        vec![
            TokenKind::KeywordType,
            TokenKind::Identifier,
            TokenKind::Equal,
            TokenKind::LeftBrace,
            TokenKind::Identifier,
            TokenKind::Colon,
            TokenKind::Identifier,
            TokenKind::RightBrace,
        ]
    );

    assert_eq!(tokens[0].span.start, 0);
    assert_eq!(tokens[0].span.end, 4);
    assert_eq!(tokens[4].lexeme, "id");
    assert_eq!(tokens[4].span.start, 17);
    assert_eq!(tokens[4].span.end, 19);
}

// Test scenario: lexes_plus_equal_as_single_token.
#[test]
// Test helper: lexes_plus_equal_as_single_token.
fn lexes_plus_equal_as_single_token() {
    let source = SourceFile::new("counter.wex", "count += 1");
    let tokens = lex_source(&source).expect("source should lex");

    let kinds: Vec<_> = tokens.iter().map(|token| token.kind.clone()).collect();
    assert_eq!(
        kinds,
        vec![TokenKind::Identifier, TokenKind::PlusEqual, TokenKind::Int,]
    );
    assert_eq!(tokens[1].lexeme, "+=");
}

// Test scenario: lexes_thin_arrow_as_single_token.
#[test]
// Test helper: lexes_thin_arrow_as_single_token.
fn lexes_thin_arrow_as_single_token() {
    let source = SourceFile::new("compact-view.wex", "h3 -> text(title)");
    let tokens = lex_source(&source).expect("source should lex");

    let kinds: Vec<_> = tokens.iter().map(|token| token.kind.clone()).collect();
    assert_eq!(
        kinds,
        vec![
            TokenKind::Identifier,
            TokenKind::ThinArrow,
            TokenKind::KeywordText,
            TokenKind::LeftParen,
            TokenKind::Identifier,
            TokenKind::RightParen,
        ]
    );
    assert_eq!(tokens[1].lexeme, "->");
}

// Test scenario: lexes_css_hex_hash_for_token_values.
#[test]
// Test helper: lexes_css_hex_hash_for_token_values.
fn lexes_css_hex_hash_for_token_values() {
    let source = SourceFile::new("tokens.wex", "color.primary: #2563eb;");
    let tokens = lex_source(&source).expect("source should lex");

    assert!(tokens.iter().any(|token| token.kind == TokenKind::Hash));
    assert!(tokens.iter().any(|token| token.lexeme == "2563"));
    assert!(tokens.iter().any(|token| token.lexeme == "eb"));
}

// Test scenario: rejects_unknown_tokens_with_structured_diagnostic.
#[test]
// Test helper: rejects_unknown_tokens_with_structured_diagnostic.
fn rejects_unknown_tokens_with_structured_diagnostic() {
    let source = SourceFile::new("unknown-token.wex", "type Product $");
    let diagnostic = lex_source(&source).expect_err("unknown token must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::UnknownToken);
    assert_eq!(diagnostic.span.expect("span").start, 13);
    assert!(diagnostic.contract.contains("Lexical grammar"));
    assert!(!diagnostic.hint.is_empty());
}

// Test scenario: rejects_unterminated_strings.
#[test]
// Test helper: rejects_unterminated_strings.
fn rejects_unterminated_strings() {
    let source = SourceFile::new("bad-string.wex", "text(\"oops)");
    let diagnostic = lex_source(&source).expect_err("unterminated string must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::UnterminatedString);
}

// Test scenario: maps_byte_offsets_to_line_columns.
#[test]
// Test helper: maps_byte_offsets_to_line_columns.
fn maps_byte_offsets_to_line_columns() {
    let source = SourceFile::new("lines.wex", "type Product\nclient component");

    assert_eq!(source.line_column(0).expect("offset 0").line, 1);
    assert_eq!(source.line_column(0).expect("offset 0").column, 1);
    assert_eq!(source.line_column(13).expect("line 2").line, 2);
    assert_eq!(source.line_column(13).expect("line 2").column, 1);
    assert!(source.line_column(source.text().len() + 1).is_none());
}

// Test scenario: tokens_json_is_machine_readable.
#[test]
// Test helper: tokens_json_is_machine_readable.
fn tokens_json_is_machine_readable() {
    let source = SourceFile::new("ProductCard.wex", "type Product = { id: ProductId }\n");
    let tokens = lex_source(&source).expect("source should lex");
    let json = emit_tokens_json(&tokens);

    assert!(json.contains(r#""tokens":[{"kind":"keyword_type","lexeme":"type""#));
    assert!(json.contains(r#""kind":"identifier","lexeme":"Product""#));
    assert!(json.contains(r#""span_start":0"#));
    assert!(json.contains(r#""span_end":4"#));
}

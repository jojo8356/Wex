use crate::{
    ast::{FixtureDecl, FixtureField, FixtureValue},
    diagnostic::Diagnostic,
    syntax::{parser::Parser, SourceSpan, TokenKind},
};

// Fixture grammar extensions for the main parser.
impl Parser<'_> {
    // Parses a top-level fixture declaration.
    pub(super) fn parse_fixture_decls(&mut self) -> Result<Vec<FixtureDecl>, Diagnostic> {
        let start = self
            .expect(TokenKind::KeywordFixture, "`fixture`")?
            .span
            .start;
        let component = self.parse_identifier("fixture component name")?;
        let target = self.parse_identifier("fixture target name")?;
        if self.check(TokenKind::Equal) {
            self.advance();
            return self.parse_fixture_array_decl(start, component, target);
        }
        if self.current_kind() == Some(&TokenKind::Identifier)
            && self.current_lexeme() == Some("repeat")
        {
            self.advance();
            return self.parse_fixture_repeat_decl(start, component, target);
        }
        if self.current_kind() == Some(&TokenKind::Identifier)
            && self.current_lexeme() == Some("table")
        {
            self.advance();
            return self.parse_fixture_table_decl(start, component, target);
        }
        self.expect(TokenKind::LeftBrace, "`{`")?;
        let fields = self.parse_fixture_fields(start)?;
        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok(vec![FixtureDecl {
            component,
            target,
            fields,
            span: SourceSpan::new(self.source.id(), start, end),
        }])
    }

    // Parses `fixture Component target = [{ ... }, { ... }]`.
    fn parse_fixture_array_decl(
        &mut self,
        start: usize,
        component: crate::ast::Identifier,
        target: crate::ast::Identifier,
    ) -> Result<Vec<FixtureDecl>, Diagnostic> {
        self.expect(TokenKind::LeftBracket, "`[`")?;
        let mut fixtures = Vec::new();
        while !self.check(TokenKind::RightBracket) {
            let object_start = self.expect(TokenKind::LeftBrace, "`{`")?.span.start;
            let fields = self.parse_fixture_fields(object_start)?;
            let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
            fixtures.push(FixtureDecl {
                component: component.clone(),
                target: target.clone(),
                fields,
                span: SourceSpan::new(self.source.id(), start, end),
            });
            if self.check(TokenKind::Comma) {
                self.advance();
            }
        }
        self.expect(TokenKind::RightBracket, "`]`")?;
        Ok(fixtures)
    }

    // Parses `fixture Component target repeat N { ... }`.
    fn parse_fixture_repeat_decl(
        &mut self,
        start: usize,
        component: crate::ast::Identifier,
        target: crate::ast::Identifier,
    ) -> Result<Vec<FixtureDecl>, Diagnostic> {
        let count_token = self.expect(TokenKind::Int, "fixture repeat count")?;
        let count = count_token.lexeme.parse::<usize>().unwrap_or(0);
        let object_start = self.expect(TokenKind::LeftBrace, "`{`")?.span.start;
        let fields = self.parse_fixture_fields(object_start)?;
        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok((0..count)
            .map(|index| FixtureDecl {
                component: component.clone(),
                target: target.clone(),
                fields: repeat_fixture_fields(&fields, index),
                span: SourceSpan::new(self.source.id(), start, end),
            })
            .collect())
    }

    // Parses `fixture Component target table { field field; value value; }`.
    fn parse_fixture_table_decl(
        &mut self,
        start: usize,
        component: crate::ast::Identifier,
        target: crate::ast::Identifier,
    ) -> Result<Vec<FixtureDecl>, Diagnostic> {
        self.expect(TokenKind::LeftBrace, "`{`")?;
        let headers = self.parse_fixture_table_headers()?;
        let mut fixtures = Vec::new();
        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    start,
                    self.previous_end(),
                )));
            }
            let row_start = self.current_span().start;
            let mut fields = Vec::new();
            for header in &headers {
                let value = self.parse_fixture_value()?;
                let end = fixture_value_span(&value).end;
                fields.push(FixtureField {
                    name: header.clone(),
                    value,
                    span: SourceSpan::new(self.source.id(), row_start, end),
                });
            }
            let row_end = self
                .expect(TokenKind::Semicolon, "`;` after fixture table row")?
                .span
                .end;
            fixtures.push(FixtureDecl {
                component: component.clone(),
                target: target.clone(),
                fields,
                span: SourceSpan::new(self.source.id(), start, row_end),
            });
        }
        self.expect(TokenKind::RightBrace, "`}`")?;
        Ok(fixtures)
    }

    // Parses the column identifiers before the first fixture table semicolon.
    fn parse_fixture_table_headers(&mut self) -> Result<Vec<crate::ast::Identifier>, Diagnostic> {
        let mut headers = Vec::new();
        while !self.check(TokenKind::Semicolon) {
            if self.check(TokenKind::RightBrace) || self.is_at_end() {
                return Err(Diagnostic::expected_token(
                    self.current_span(),
                    "fixture table header",
                    "Fixture table declaration",
                ));
            }
            headers.push(self.parse_identifier("fixture table header")?);
            if self.check(TokenKind::Comma) {
                self.advance();
            }
        }
        self.expect(TokenKind::Semicolon, "`;` after fixture table headers")?;
        Ok(headers)
    }

    // Parses object-style fixture fields until a closing brace.
    fn parse_fixture_fields(
        &mut self,
        block_start: usize,
    ) -> Result<Vec<FixtureField>, Diagnostic> {
        let mut fields = Vec::new();
        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    block_start,
                    self.previous_end(),
                )));
            }
            let field_start = self.current_span().start;
            let name = self.parse_identifier("fixture field name")?;
            self.expect(TokenKind::Colon, "`:`")?;
            let value = self.parse_fixture_value()?;
            let end = fixture_value_span(&value).end;
            fields.push(FixtureField {
                name,
                value,
                span: SourceSpan::new(self.source.id(), field_start, end),
            });
            if self.check(TokenKind::Comma) {
                self.advance();
            }
        }
        Ok(fields)
    }

    // Parses scalar, object, or array fixture values.
    fn parse_fixture_value(&mut self) -> Result<FixtureValue, Diagnostic> {
        let token = self.advance();
        match token.kind {
            TokenKind::String => Ok(FixtureValue::String(
                super::trim_string_quotes(&token.lexeme),
                token.span,
            )),
            TokenKind::Int => Ok(FixtureValue::Int(
                token.lexeme.parse().unwrap_or(0),
                token.span,
            )),
            TokenKind::Identifier if token.lexeme == "true" || token.lexeme == "false" => {
                Ok(FixtureValue::Bool(token.lexeme == "true", token.span))
            }
            TokenKind::KeywordNone => Ok(FixtureValue::None(token.span)),
            TokenKind::KeywordSome => {
                self.expect(TokenKind::LeftParen, "`(`")?;
                let value = self.parse_fixture_value()?;
                let end = self.expect(TokenKind::RightParen, "`)`")?.span.end;
                Ok(with_fixture_value_span(
                    value,
                    SourceSpan::new(self.source.id(), token.span.start, end),
                ))
            }
            TokenKind::LeftBrace => {
                let fields = self.parse_fixture_fields(token.span.start)?;
                let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
                Ok(FixtureValue::Object(
                    fields,
                    SourceSpan::new(self.source.id(), token.span.start, end),
                ))
            }
            TokenKind::LeftBracket => {
                let mut items = Vec::new();
                while !self.check(TokenKind::RightBracket) {
                    if self.is_at_end() {
                        return Err(Diagnostic::missing_block_close(SourceSpan::new(
                            self.source.id(),
                            token.span.start,
                            self.previous_end(),
                        )));
                    }
                    items.push(self.parse_fixture_value()?);
                    if self.check(TokenKind::Comma) {
                        self.advance();
                    }
                }
                let end = self.expect(TokenKind::RightBracket, "`]`")?.span.end;
                Ok(FixtureValue::Array(
                    items,
                    SourceSpan::new(self.source.id(), token.span.start, end),
                ))
            }
            _ => Err(Diagnostic::expected_token(
                token.span,
                "fixture value",
                "Fixture declaration",
            )),
        }
    }
}

// Returns the source span for any fixture value variant.
fn fixture_value_span(value: &FixtureValue) -> SourceSpan {
    match value {
        FixtureValue::String(_, span)
        | FixtureValue::Int(_, span)
        | FixtureValue::Bool(_, span)
        | FixtureValue::None(span)
        | FixtureValue::Object(_, span)
        | FixtureValue::Array(_, span) => *span,
    }
}

// Expands one repeat fixture object for a zero-based index.
fn repeat_fixture_fields(fields: &[FixtureField], index: usize) -> Vec<FixtureField> {
    fields
        .iter()
        .map(|field| FixtureField {
            name: field.name.clone(),
            value: repeat_fixture_value(&field.value, index),
            span: field.span,
        })
        .collect()
}

// Expands string placeholders recursively in repeated fixture values.
fn repeat_fixture_value(value: &FixtureValue, index: usize) -> FixtureValue {
    match value {
        FixtureValue::String(text, span) => FixtureValue::String(
            text.replace("{index_1}", &(index + 1).to_string())
                .replace("{index}", &index.to_string()),
            *span,
        ),
        FixtureValue::Object(fields, span) => {
            FixtureValue::Object(repeat_fixture_fields(fields, index), *span)
        }
        FixtureValue::Array(items, span) => FixtureValue::Array(
            items
                .iter()
                .map(|item| repeat_fixture_value(item, index))
                .collect(),
            *span,
        ),
        FixtureValue::Int(_, _) | FixtureValue::Bool(_, _) | FixtureValue::None(_) => value.clone(),
    }
}

// Rewrites a fixture value span after parsing a wrapper like `Some(...)`.
fn with_fixture_value_span(value: FixtureValue, span: SourceSpan) -> FixtureValue {
    match value {
        FixtureValue::String(text, _) => FixtureValue::String(text, span),
        FixtureValue::Int(value, _) => FixtureValue::Int(value, span),
        FixtureValue::Bool(value, _) => FixtureValue::Bool(value, span),
        FixtureValue::None(_) => FixtureValue::None(span),
        FixtureValue::Object(fields, _) => FixtureValue::Object(fields, span),
        FixtureValue::Array(items, _) => FixtureValue::Array(items, span),
    }
}

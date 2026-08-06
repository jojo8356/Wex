use crate::{
    ast::{FixtureDecl, FixtureField, FixtureValue},
    diagnostic::Diagnostic,
    syntax::{parser::Parser, SourceSpan, TokenKind},
};

// Fixture grammar extensions for the main parser.
impl Parser<'_> {
    // Parses a top-level fixture declaration.
    pub(super) fn parse_fixture_decl(&mut self) -> Result<FixtureDecl, Diagnostic> {
        let start = self
            .expect(TokenKind::KeywordFixture, "`fixture`")?
            .span
            .start;
        let component = self.parse_identifier("fixture component name")?;
        let target = self.parse_identifier("fixture target name")?;
        self.expect(TokenKind::LeftBrace, "`{`")?;
        let fields = self.parse_fixture_fields(start)?;
        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok(FixtureDecl {
            component,
            target,
            fields,
            span: SourceSpan::new(self.source.id(), start, end),
        })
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
        | FixtureValue::Object(_, span)
        | FixtureValue::Array(_, span) => *span,
    }
}

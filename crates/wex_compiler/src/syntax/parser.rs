use crate::{
    ast::{
        Attribute, AttributeValue, BinaryOp, ClientComponentDecl, ComponentBody, ElementNode, Expr,
        FieldDecl, ForNode, FragmentNode, Identifier, IfNode, ImportDecl, InlineStyleBlock, Item,
        MatchArm, MatchNode, MatchPattern, MediaRule, PageDecl, ParamDecl, Program, SeoDecl,
        SeoField, StateDecl, StyleDeclaration, StyleItem, StyleRule, StyleSheet, TailwindClassItem,
        TailwindClassSet, TextNode, TokenDecl, TokenSheet, TypeAliasDecl, TypeCheckArg,
        TypeCheckDecl, TypeDecl, TypeExpr, ViewBlock, ViewNode,
    },
    diagnostic::Diagnostic,
    syntax::{lex_source, SourceFile, SourceSpan, Token, TokenKind},
};

mod fixture;

/// Parses a Wex source file into an AST program.
pub fn parse_source(source: &SourceFile) -> Result<Program, Diagnostic> {
    let tokens = lex_source(source)?;
    Parser::new(source, tokens).parse_program()
}

// Recursive-descent parser over a token stream.
struct Parser<'a> {
    // Source file backing token spans.
    source: &'a SourceFile,
    // Tokens produced by the lexer.
    tokens: Vec<Token>,
    // Current token index.
    pos: usize,
}

// Parser entrypoints and grammar productions.
impl<'a> Parser<'a> {
    // Creates a parser at the start of the token stream.
    fn new(source: &'a SourceFile, tokens: Vec<Token>) -> Self {
        Self {
            source,
            tokens,
            pos: 0,
        }
    }

    // Parses the top-level program item list.
    fn parse_program(&mut self) -> Result<Program, Diagnostic> {
        let start = self.current_span().start;
        let mut items = Vec::new();
        let mut page_count = 0;

        while !self.is_at_end() {
            if self.check(TokenKind::KeywordFixture) {
                items.extend(self.parse_fixture_decls()?.into_iter().map(Item::Fixture));
                continue;
            }

            let item = match self.current_kind() {
                Some(TokenKind::KeywordImport) => Item::Import(self.parse_import_decl()?),
                Some(TokenKind::KeywordSeo) => Item::Seo(self.parse_seo_decl()?),
                Some(TokenKind::KeywordState) => Item::State(self.parse_state_decl()?),
                Some(TokenKind::KeywordStyle) => Item::Style(self.parse_top_level_style_decl()?),
                Some(TokenKind::Identifier) if self.current_lexeme() == Some("tokens") => {
                    Item::Tokens(self.parse_token_sheet_decl()?)
                }
                Some(TokenKind::KeywordType) => Item::Type(self.parse_type_decl()?),
                Some(TokenKind::KeywordClient) => {
                    Item::ClientComponent(self.parse_client_component_decl()?)
                }
                Some(TokenKind::KeywordPage) => {
                    page_count += 1;
                    if page_count > 1 {
                        return Err(Diagnostic::expected_token(
                            self.current_span(),
                            "at most one `page` declaration per file",
                            "Program grammar",
                        ));
                    }
                    Item::Page(self.parse_page_decl()?)
                }
                _ => {
                    return Err(Diagnostic::expected_token(
                        self.current_span(),
                        "top-level item",
                        "Program grammar",
                    ));
                }
            };
            items.push(item);
        }

        Ok(Program {
            items,
            span: SourceSpan::new(self.source.id(), start, self.previous_end()),
        })
    }

    // Parses an import declaration (`import "./file.wex"` or `import icons from "lucide"`).
    fn parse_import_decl(&mut self) -> Result<ImportDecl, Diagnostic> {
        let start = self
            .expect(TokenKind::KeywordImport, "`import`")?
            .span
            .start;

        if self.check(TokenKind::KeywordIcons) {
            self.advance();
            self.expect(TokenKind::KeywordFrom, "`from`")?;
            let provider_tok = self.expect(TokenKind::String, "icon provider name string (e.g. \"lucide\")")?;
            let end = provider_tok.span.end;
            if self.check(TokenKind::Semicolon) {
                self.advance();
            }
            let provider = trim_string_quotes(&provider_tok.lexeme);
            return Ok(ImportDecl {
                path: provider.clone(),
                is_icons: true,
                provider,
                span: SourceSpan::new(self.source.id(), start, end),
            });
        }

        let path = self.expect(TokenKind::String, "import path string")?;
        let end = path.span.end;
        if self.check(TokenKind::Semicolon) {
            self.advance();
        }

        Ok(ImportDecl {
            path: trim_string_quotes(&path.lexeme),
            is_icons: false,
            provider: String::new(),
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses a top-level scoped stylesheet from a companion `.styles.wex` file.
    fn parse_top_level_style_decl(&mut self) -> Result<StyleSheet, Diagnostic> {
        self.expect(TokenKind::KeywordStyle, "`style`")?;
        self.expect(TokenKind::KeywordScoped, "`scoped`")?;
        self.parse_style_sheet()
    }

    // Parses `tokens Component { space.1: 4px; }` declarations.
    fn parse_token_sheet_decl(&mut self) -> Result<TokenSheet, Diagnostic> {
        let start = self
            .parse_identifier("tokens")
            .map(|ident| ident.span.start)?;
        let component = self.parse_identifier("token component name")?;
        self.expect(TokenKind::LeftBrace, "`{`")?;
        let mut tokens = Vec::new();
        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    start,
                    self.previous_end(),
                )));
            }
            let token_start = self.current_span().start;
            let name = self.parse_token_name()?;
            self.expect(TokenKind::Colon, "`:`")?;
            let value = self.collect_raw_until(TokenKind::Semicolon)?;
            if value.is_empty() {
                return Err(Diagnostic::invalid_style_syntax(self.current_span()));
            }
            let end = self
                .expect(TokenKind::Semicolon, "`;` after token value")?
                .span
                .end;
            tokens.push(TokenDecl {
                name,
                value,
                span: SourceSpan::new(self.source.id(), token_start, end),
            });
        }
        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok(TokenSheet {
            component,
            tokens,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses dotted token names such as `space.1` or `color.surface`.
    fn parse_token_name(&mut self) -> Result<String, Diagnostic> {
        let mut name = self.parse_token_name_part()?;
        while self.check(TokenKind::Dot) {
            self.advance();
            name.push('.');
            name.push_str(&self.parse_token_name_part()?);
        }
        Ok(name)
    }

    // Parses one segment of a token name.
    fn parse_token_name_part(&mut self) -> Result<String, Diagnostic> {
        let token = self.advance();
        match token.kind {
            TokenKind::Identifier
            | TokenKind::Int
            | TokenKind::KeywordClient
            | TokenKind::KeywordComponent
            | TokenKind::KeywordElse
            | TokenKind::KeywordFixture
            | TokenKind::KeywordFor
            | TokenKind::KeywordFragment
            | TokenKind::KeywordIf
            | TokenKind::KeywordImport
            | TokenKind::KeywordIn
            | TokenKind::KeywordKey
            | TokenKind::KeywordMatch
            | TokenKind::KeywordNone
            | TokenKind::KeywordPage
            | TokenKind::KeywordScoped
            | TokenKind::KeywordSeo
            | TokenKind::KeywordSome
            | TokenKind::KeywordState
            | TokenKind::KeywordStyle
            | TokenKind::KeywordText
            | TokenKind::KeywordType
            | TokenKind::KeywordView
            | TokenKind::KeywordWhen => Ok(token.lexeme),
            _ => Err(Diagnostic::expected_token(
                token.span,
                "token name segment",
                "Token declaration",
            )),
        }
    }

    // Parses a component SEO declaration.
    fn parse_seo_decl(&mut self) -> Result<SeoDecl, Diagnostic> {
        let start = self.expect(TokenKind::KeywordSeo, "`seo`")?.span.start;
        let component = self.parse_identifier("SEO component name")?;
        self.expect(TokenKind::LeftBrace, "`{`")?;
        let mut fields = Vec::new();
        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    start,
                    self.previous_end(),
                )));
            }
            let field_start = self.current_span().start;
            let name = self.parse_identifier("SEO field name")?;
            self.expect(TokenKind::Colon, "`:`")?;
            let value = self.expect(TokenKind::String, "SEO field string value")?;
            let end = value.span.end;
            fields.push(SeoField {
                name,
                value: trim_string_quotes(&value.lexeme),
                span: SourceSpan::new(self.source.id(), field_start, end),
            });
            if self.check(TokenKind::Comma) || self.check(TokenKind::Semicolon) {
                self.advance();
            }
        }
        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok(SeoDecl {
            component,
            fields,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses a component state declaration.
    fn parse_state_decl(&mut self) -> Result<StateDecl, Diagnostic> {
        let start = self.expect(TokenKind::KeywordState, "`state`")?.span.start;
        let component = self.parse_identifier("state component name")?;
        let target = self.parse_identifier("state target name")?;
        self.expect(TokenKind::Colon, "`:`")?;
        let type_expr = self.parse_type_expr()?;
        let end = type_expr.span.end;
        if self.check(TokenKind::Semicolon) {
            self.advance();
        }

        Ok(StateDecl {
            component,
            target,
            type_expr,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses object type declarations and scalar aliases.
    fn parse_type_decl(&mut self) -> Result<TypeDecl, Diagnostic> {
        let start = self.expect(TokenKind::KeywordType, "`type`")?.span.start;
        let name = self.parse_identifier("type name")?;
        self.expect(TokenKind::Equal, "`=`")?;

        if !self.check(TokenKind::LeftBrace) {
            let base = self.parse_type_expr()?;
            let checks = self.parse_type_checks()?;
            let end = checks
                .last()
                .map(|check| check.span.end)
                .unwrap_or(base.span.end);
            if self.check(TokenKind::Semicolon) {
                self.advance();
            }
            return Ok(TypeDecl {
                name,
                fields: Vec::new(),
                alias: Some(TypeAliasDecl { base, checks }),
                span: SourceSpan::new(self.source.id(), start, end),
            });
        }

        self.expect(TokenKind::LeftBrace, "`{`")?;
        let mut fields = Vec::new();
        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::expected_token(
                    self.current_span(),
                    "`}`",
                    "Type declaration",
                ));
            }

            let field_start = self.current_span().start;
            let field_name = self.parse_identifier("field name")?;
            if !self.check(TokenKind::Colon) {
                return Err(Diagnostic::expected_type_field_colon(
                    self.current_span(),
                    &field_name.name,
                ));
            }
            self.advance();
            let type_expr = self.parse_type_expr()?;
            let end = type_expr.span.end;
            fields.push(FieldDecl {
                name: field_name,
                type_expr,
                span: SourceSpan::new(self.source.id(), field_start, end),
            });

            if self.check(TokenKind::Comma) {
                self.advance();
            }
        }

        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok(TypeDecl {
            name,
            fields,
            alias: None,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses `@check(...)` declarations attached to scalar aliases.
    fn parse_type_checks(&mut self) -> Result<Vec<TypeCheckDecl>, Diagnostic> {
        let mut checks = Vec::new();
        while self.check(TokenKind::At) {
            let start = self.advance().span.start;
            let name = self.parse_identifier("type check name")?;
            self.expect(TokenKind::LeftParen, "`(`")?;
            let mut args = Vec::new();
            if !self.check(TokenKind::RightParen) {
                loop {
                    let token = self.advance();
                    let arg = match token.kind {
                        TokenKind::String => {
                            TypeCheckArg::String(trim_string_quotes(&token.lexeme), token.span)
                        }
                        TokenKind::Int => {
                            TypeCheckArg::Int(token.lexeme.parse().unwrap_or(0), token.span)
                        }
                        TokenKind::Identifier
                            if token.lexeme == "true" || token.lexeme == "false" =>
                        {
                            TypeCheckArg::Bool(token.lexeme == "true", token.span)
                        }
                        _ => {
                            return Err(Diagnostic::expected_token(
                                token.span,
                                "type check argument",
                                "Type check grammar",
                            ))
                        }
                    };
                    args.push(arg);
                    if !self.check(TokenKind::Comma) {
                        break;
                    }
                    self.advance();
                }
            }
            let end = self.expect(TokenKind::RightParen, "`)`")?.span.end;
            checks.push(TypeCheckDecl {
                name,
                args,
                span: SourceSpan::new(self.source.id(), start, end),
            });
        }
        Ok(checks)
    }

    // Parses a `client component` declaration.
    fn parse_client_component_decl(&mut self) -> Result<ClientComponentDecl, Diagnostic> {
        let start = self
            .expect(TokenKind::KeywordClient, "`client`")?
            .span
            .start;
        self.expect(TokenKind::KeywordComponent, "`component`")?;
        let name = self.parse_identifier("component name")?;
        self.expect(TokenKind::LeftParen, "`(`")?;
        let params = self.parse_params()?;
        self.expect(TokenKind::RightParen, "`)`")?;
        let body = self.parse_component_body()?;
        let end = body.span.end;

        Ok(ClientComponentDecl {
            name,
            params,
            body,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses a route-level `page` declaration.
    fn parse_page_decl(&mut self) -> Result<PageDecl, Diagnostic> {
        let start = self.expect(TokenKind::KeywordPage, "`page`")?.span.start;
        let name = self.parse_identifier("page name")?;
        let body_start = self.expect(TokenKind::LeftBrace, "`{`")?.span.start;
        let mut states = Vec::new();
        while self.check(TokenKind::KeywordState) {
            states.push(self.parse_page_state_decl(&name)?);
        }
        if !self.check(TokenKind::KeywordView) {
            return Err(Diagnostic::missing_view_block(SourceSpan::new(
                self.source.id(),
                body_start,
                self.current_span().end,
            )));
        }
        self.advance();
        let view = self.parse_view_block()?;
        let style_scoped = if self.check(TokenKind::KeywordStyle) {
            self.advance();
            self.expect(TokenKind::KeywordScoped, "`scoped`")?;
            Some(self.parse_style_sheet()?)
        } else {
            None
        };
        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;

        Ok(PageDecl {
            name,
            states,
            body: ComponentBody {
                view,
                style_scoped,
                span: SourceSpan::new(self.source.id(), body_start, end),
            },
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses state declared inside a page body.
    fn parse_page_state_decl(&mut self, page_name: &Identifier) -> Result<StateDecl, Diagnostic> {
        let start = self.expect(TokenKind::KeywordState, "`state`")?.span.start;
        let target = self.parse_identifier("state target name")?;
        self.expect(TokenKind::Colon, "`:`")?;
        let type_expr = self.parse_type_expr()?;
        let mut end = type_expr.span.end;
        if self.check(TokenKind::Equal) {
            self.advance();
            end = self.skip_state_initializer();
        }
        if self.check(TokenKind::Semicolon) {
            end = self.advance().span.end;
        }

        Ok(StateDecl {
            component: page_name.clone(),
            target,
            type_expr,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Skips a page-state initializer until the next body item boundary.
    fn skip_state_initializer(&mut self) -> usize {
        let mut end = self.previous_end();
        let mut depth = 0_i32;
        while !self.is_at_end() {
            if depth == 0
                && (self.check(TokenKind::Semicolon)
                    || self.check(TokenKind::KeywordState)
                    || self.check(TokenKind::KeywordView)
                    || self.check(TokenKind::KeywordStyle)
                    || self.check(TokenKind::RightBrace))
            {
                break;
            }
            match self.current_kind() {
                Some(TokenKind::LeftBrace | TokenKind::LeftParen | TokenKind::LeftBracket) => {
                    depth += 1;
                }
                Some(TokenKind::RightBrace | TokenKind::RightParen | TokenKind::RightBracket) => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                _ => {}
            }
            end = self.advance().span.end;
        }
        end
    }

    // Parses component parameter declarations.
    fn parse_params(&mut self) -> Result<Vec<ParamDecl>, Diagnostic> {
        let mut params = Vec::new();
        if self.check(TokenKind::RightParen) {
            return Ok(params);
        }

        loop {
            let start = self.current_span().start;
            let name = self.parse_identifier("parameter name")?;
            self.expect(TokenKind::Colon, "`:`")?;
            let type_expr = self.parse_type_expr()?;
            let end = type_expr.span.end;
            params.push(ParamDecl {
                name,
                type_expr,
                span: SourceSpan::new(self.source.id(), start, end),
            });

            if !self.check(TokenKind::Comma) {
                break;
            }
            self.advance();
        }

        Ok(params)
    }

    // Parses a component body with required view block and optional scoped style block.
    fn parse_component_body(&mut self) -> Result<ComponentBody, Diagnostic> {
        let start = self.expect(TokenKind::LeftBrace, "`{`")?.span.start;
        if !self.check(TokenKind::KeywordView) {
            return Err(Diagnostic::missing_view_block(SourceSpan::new(
                self.source.id(),
                start,
                self.current_span().end,
            )));
        }

        self.advance();
        let view = self.parse_view_block()?;

        let style_scoped = if self.check(TokenKind::KeywordStyle) {
            self.advance();
            self.expect(TokenKind::KeywordScoped, "`scoped`")?;
            Some(self.parse_style_sheet()?)
        } else {
            None
        };

        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;

        Ok(ComponentBody {
            view,
            style_scoped,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses a view block.
    fn parse_view_block(&mut self) -> Result<ViewBlock, Diagnostic> {
        let start = self.expect(TokenKind::LeftBrace, "`{`")?.span.start;
        let mut nodes = Vec::new();

        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    start,
                    self.previous_end(),
                )));
            }

            nodes.push(self.parse_view_node()?);
        }

        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok(ViewBlock {
            nodes,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses one view node.
    fn parse_view_node(&mut self) -> Result<ViewNode, Diagnostic> {
        match self.current_kind() {
            Some(TokenKind::Identifier) => Ok(ViewNode::Element(self.parse_element_node()?)),
            Some(TokenKind::KeywordText) => Ok(ViewNode::Text(self.parse_text_node()?)),
            Some(TokenKind::KeywordFragment) => Ok(ViewNode::Fragment(self.parse_fragment_node()?)),
            Some(TokenKind::KeywordIf) => Ok(ViewNode::If(self.parse_if_node()?)),
            Some(TokenKind::KeywordFor) => Ok(ViewNode::For(self.parse_for_node()?)),
            Some(TokenKind::KeywordMatch) => Ok(ViewNode::Match(self.parse_match_node()?)),
            _ => Err(Diagnostic::unexpected_view_node(self.current_span())),
        }
    }

    // Parses an HTML element view node.
    fn parse_element_node(&mut self) -> Result<ElementNode, Diagnostic> {
        let tag = self.parse_identifier("HTML tag")?;
        let start = tag.span.start;
        let attributes = if self.check(TokenKind::LeftParen) {
            self.advance();
            let attributes = self.parse_attributes()?;
            self.expect(TokenKind::RightParen, "`)`")?;
            attributes
        } else {
            Vec::new()
        };

        let (children, end) = if self.check(TokenKind::ThinArrow) {
            self.advance();
            let child = self.parse_view_node()?;
            let end = view_node_end(&child);
            (vec![child], end)
        } else if self.check(TokenKind::LeftBrace) {
            let block = self.parse_view_block()?;
            (block.nodes, block.span.end)
        } else {
            (Vec::new(), self.previous_end())
        };

        Ok(ElementNode {
            tag,
            attributes,
            children,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses an element attribute list.
    fn parse_attributes(&mut self) -> Result<Vec<Attribute>, Diagnostic> {
        let mut attributes = Vec::new();
        if self.check(TokenKind::RightParen) {
            return Ok(attributes);
        }

        loop {
            let start = self.current_span().start;
            let name = self.parse_attribute_name()?;
            let value = if name.name == "style" && self.check(TokenKind::LeftParen) {
                return Err(Diagnostic::style_call_post_mvp(name.span));
            } else {
                self.expect(TokenKind::Colon, "`:`")?;
                self.parse_attribute_value(&name)?
            };
            let end = value.span().end;
            attributes.push(Attribute {
                name,
                value,
                span: SourceSpan::new(self.source.id(), start, end),
            });

            if !self.check(TokenKind::Comma) {
                break;
            }
            self.advance();
        }

        Ok(attributes)
    }

    // Parses an attribute value, including inline style and Tailwind forms.
    fn parse_attribute_value(&mut self, name: &Identifier) -> Result<AttributeValue, Diagnostic> {
        if name.name == "style" && self.check(TokenKind::LeftBrace) {
            return Ok(AttributeValue::InlineStyle(
                self.parse_inline_style_block()?,
            ));
        }

        if name.name == "class"
            && self.current_kind() == Some(&TokenKind::Identifier)
            && self.current_lexeme() == Some("tw")
        {
            return Ok(AttributeValue::Tailwind(self.parse_tailwind_class_set()?));
        }

        Ok(AttributeValue::Expr(self.parse_expr()?))
    }

    // Parses an attribute name, allowing the reserved `style` keyword as an attribute.
    fn parse_attribute_name(&mut self) -> Result<Identifier, Diagnostic> {
        if self.check(TokenKind::KeywordStyle) {
            let token = self.advance();
            return Ok(Identifier {
                name: token.lexeme,
                span: token.span,
            });
        }

        self.parse_identifier("attribute name")
    }

    // Parses a `text(...)` view node.
    fn parse_text_node(&mut self) -> Result<TextNode, Diagnostic> {
        let start = self.expect(TokenKind::KeywordText, "`text`")?.span.start;
        self.expect(TokenKind::LeftParen, "`(`")?;
        let value = self.parse_expr()?;
        let end = self.expect(TokenKind::RightParen, "`)`")?.span.end;
        Ok(TextNode {
            value,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses a `fragment { ... }` node.
    fn parse_fragment_node(&mut self) -> Result<FragmentNode, Diagnostic> {
        let start = self
            .expect(TokenKind::KeywordFragment, "`fragment`")?
            .span
            .start;
        let block = self.parse_view_block()?;
        Ok(FragmentNode {
            children: block.nodes,
            span: SourceSpan::new(self.source.id(), start, block.span.end),
        })
    }

    // Parses an `if` view node with optional else branch.
    fn parse_if_node(&mut self) -> Result<IfNode, Diagnostic> {
        let start = self.expect(TokenKind::KeywordIf, "`if`")?.span.start;
        let condition = self.parse_expr()?;
        let then_branch = self.parse_view_block()?;
        let else_branch = if self.check(TokenKind::KeywordElse) {
            self.advance();
            Some(self.parse_view_block()?)
        } else {
            None
        };
        let end = else_branch
            .as_ref()
            .map(|branch| branch.span.end)
            .unwrap_or(then_branch.span.end);

        Ok(IfNode {
            condition,
            then_branch,
            else_branch,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses a keyed or unkeyed `for` view node.
    fn parse_for_node(&mut self) -> Result<ForNode, Diagnostic> {
        let start = self.expect(TokenKind::KeywordFor, "`for`")?.span.start;
        let binding = self.parse_identifier("for binding")?;
        self.expect(TokenKind::KeywordIn, "`in`")?;
        let iterable = self.parse_expr()?;
        let key = if self.check(TokenKind::KeywordKey) {
            self.advance();
            Some(self.parse_expr()?)
        } else {
            None
        };
        let body = self.parse_view_block()?;
        let end = body.span.end;

        Ok(ForNode {
            binding,
            iterable,
            key,
            body,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses an option-style `match` view node.
    fn parse_match_node(&mut self) -> Result<MatchNode, Diagnostic> {
        let start = self.expect(TokenKind::KeywordMatch, "`match`")?.span.start;
        let expr = self.parse_expr()?;
        self.expect(TokenKind::LeftBrace, "`{`")?;
        let mut arms = Vec::new();

        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    start,
                    self.previous_end(),
                )));
            }
            arms.push(self.parse_match_arm()?);
        }

        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok(MatchNode {
            expr,
            arms,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses a `Some(binding)` or `None` match arm.
    fn parse_match_arm(&mut self) -> Result<MatchArm, Diagnostic> {
        let start = self.current_span().start;
        let pattern = if self.check(TokenKind::KeywordSome) {
            self.advance();
            self.expect(TokenKind::LeftParen, "`(`")?;
            let binding = self.parse_identifier("Some binding")?;
            self.expect(TokenKind::RightParen, "`)`")?;
            MatchPattern::Some(binding)
        } else if self.check(TokenKind::KeywordNone) {
            let span = self.advance().span;
            MatchPattern::None(span)
        } else {
            return Err(Diagnostic::invalid_match_pattern(self.current_span()));
        };

        let body = self.parse_view_block()?;
        let end = body.span.end;
        Ok(MatchArm {
            pattern,
            body,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses a scoped style sheet.
    fn parse_style_sheet(&mut self) -> Result<StyleSheet, Diagnostic> {
        let start = self.expect(TokenKind::LeftBrace, "`{`")?.span.start;
        let mut items = Vec::new();

        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    start,
                    self.previous_end(),
                )));
            }

            if self.check(TokenKind::At) {
                items.push(StyleItem::Media(self.parse_media_rule()?));
            } else {
                items.push(StyleItem::Rule(self.parse_style_rule()?));
            }
        }

        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok(StyleSheet {
            items,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses an `@media` rule inside scoped styles.
    fn parse_media_rule(&mut self) -> Result<MediaRule, Diagnostic> {
        let start = self.expect(TokenKind::At, "`@`")?.span.start;
        let media_name = self.parse_identifier("media")?;
        if media_name.name != "media" {
            return Err(Diagnostic::invalid_style_syntax(media_name.span));
        }

        let query_start = self.current_span().start;
        let query = self.collect_raw_until(TokenKind::LeftBrace)?;
        self.expect(TokenKind::LeftBrace, "`{`")?;
        let mut rules = Vec::new();
        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    start,
                    self.previous_end(),
                )));
            }
            rules.push(self.parse_style_rule()?);
        }
        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;

        Ok(MediaRule {
            query: if query.is_empty() {
                self.source.text()[query_start..query_start].to_string()
            } else {
                query
            },
            rules,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses a scoped CSS selector rule.
    fn parse_style_rule(&mut self) -> Result<StyleRule, Diagnostic> {
        let start = self.current_span().start;
        let selector = self.collect_raw_until(TokenKind::LeftBrace)?;
        if selector.is_empty() {
            return Err(Diagnostic::invalid_style_syntax(self.current_span()));
        }
        self.expect(TokenKind::LeftBrace, "`{`")?;
        let declarations = self.parse_style_declarations()?;
        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;

        Ok(StyleRule {
            selector,
            declarations,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses an inline `style: { ... }` block.
    fn parse_inline_style_block(&mut self) -> Result<InlineStyleBlock, Diagnostic> {
        let start = self.expect(TokenKind::LeftBrace, "`{`")?.span.start;
        let declarations = self.parse_style_declarations()?;
        let end = self.expect(TokenKind::RightBrace, "`}`")?.span.end;
        Ok(InlineStyleBlock {
            declarations,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses CSS declarations until the current block closes.
    fn parse_style_declarations(&mut self) -> Result<Vec<StyleDeclaration>, Diagnostic> {
        let mut declarations = Vec::new();
        while !self.check(TokenKind::RightBrace) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(self.current_span()));
            }
            let start = self.current_span().start;
            let property = self.parse_identifier("CSS property")?;
            self.expect(TokenKind::Colon, "`:`")?;
            let value = self.collect_raw_until(TokenKind::Semicolon)?;
            if value.is_empty() {
                return Err(Diagnostic::invalid_style_syntax(self.current_span()));
            }
            let end = self.expect(TokenKind::Semicolon, "`;`")?.span.end;
            declarations.push(StyleDeclaration {
                property,
                value,
                span: SourceSpan::new(self.source.id(), start, end),
            });
        }

        Ok(declarations)
    }

    // Parses `tw([ "classes" when condition ])`.
    fn parse_tailwind_class_set(&mut self) -> Result<TailwindClassSet, Diagnostic> {
        let start = self.parse_identifier("tw").map(|ident| ident.span.start)?;
        self.expect(TokenKind::LeftParen, "`(`")?;
        self.expect(TokenKind::LeftBracket, "`[`")?;
        let mut items = Vec::new();

        while !self.check(TokenKind::RightBracket) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    start,
                    self.previous_end(),
                )));
            }

            let class_token = self.expect(TokenKind::String, "Tailwind class string")?;
            let condition = if self.check(TokenKind::KeywordWhen) {
                self.advance();
                Some(self.parse_expr()?)
            } else {
                None
            };
            let end = condition
                .as_ref()
                .map(Expr::span)
                .map(|span| span.end)
                .unwrap_or(class_token.span.end);
            items.push(TailwindClassItem {
                classes: trim_string_quotes(&class_token.lexeme),
                condition,
                span: SourceSpan::new(self.source.id(), class_token.span.start, end),
            });
        }

        self.expect(TokenKind::RightBracket, "`]`")?;
        let end = self.expect(TokenKind::RightParen, "`)`")?.span.end;
        Ok(TailwindClassSet {
            items,
            span: SourceSpan::new(self.source.id(), start, end),
        })
    }

    // Parses an expression, including handler lambdas.
    fn parse_expr(&mut self) -> Result<Expr, Diagnostic> {
        if self.current_kind() == Some(&TokenKind::Identifier)
            && self.peek_kind(1) == Some(&TokenKind::Arrow)
        {
            let param = self.parse_identifier("lambda parameter")?;
            let start = param.span.start;
            self.expect(TokenKind::Arrow, "`=>`")?;
            let body = self.parse_expr()?;
            let end = body.span().end;
            return Ok(Expr::HandlerLambda {
                param,
                body: Box::new(body),
                span: SourceSpan::new(self.source.id(), start, end),
            });
        }

        self.parse_assignment_expr()
    }

    // Parses assignment and `+=` sugar with right associativity.
    fn parse_assignment_expr(&mut self) -> Result<Expr, Diagnostic> {
        let expr = self.parse_binary_expr()?;
        if self.check(TokenKind::PlusEqual) {
            self.advance();
            let right = self.parse_assignment_expr()?;
            let value_span = SourceSpan::new(self.source.id(), expr.span().start, right.span().end);
            let value = Expr::Binary {
                left: Box::new(expr.clone()),
                op: BinaryOp::Plus,
                right: Box::new(right),
                span: value_span,
            };
            let span = SourceSpan::new(self.source.id(), expr.span().start, value.span().end);
            return Ok(Expr::Assignment {
                target: Box::new(expr),
                value: Box::new(value),
                span,
            });
        }

        if !self.check(TokenKind::Equal) {
            return Ok(expr);
        }

        self.advance();
        let value = self.parse_assignment_expr()?;
        let span = SourceSpan::new(self.source.id(), expr.span().start, value.span().end);
        Ok(Expr::Assignment {
            target: Box::new(expr),
            value: Box::new(value),
            span,
        })
    }

    // Parses left-associative binary expressions.
    fn parse_binary_expr(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_postfix_expr()?;

        while matches!(
            self.current_kind(),
            Some(TokenKind::EqualEqual | TokenKind::Plus | TokenKind::Less | TokenKind::Greater)
        ) {
            let op_token = self.advance();
            let op = match op_token.kind {
                TokenKind::EqualEqual => BinaryOp::EqualEqual,
                TokenKind::Plus => BinaryOp::Plus,
                TokenKind::Less => BinaryOp::Less,
                TokenKind::Greater => BinaryOp::Greater,
                _ => unreachable!("guarded by matches"),
            };
            let right = self.parse_postfix_expr()?;
            let start = expr.span().start;
            let end = right.span().end;
            expr = Expr::Binary {
                left: Box::new(expr),
                op,
                right: Box::new(right),
                span: SourceSpan::new(self.source.id(), start, end),
            };
        }

        Ok(expr)
    }

    // Parses field access and function-call postfix chains.
    fn parse_postfix_expr(&mut self) -> Result<Expr, Diagnostic> {
        let mut expr = self.parse_primary_expr()?;

        loop {
            if self.check(TokenKind::Dot) {
                self.advance();
                let field = self.parse_identifier("field name")?;
                let span = SourceSpan::new(self.source.id(), expr.span().start, field.span.end);
                expr = Expr::FieldAccess {
                    base: Box::new(expr),
                    field,
                    span,
                };
                continue;
            }

            if self.check(TokenKind::LeftParen) {
                self.advance();
                let args = self.parse_call_args()?;
                let end = self.expect(TokenKind::RightParen, "`)`")?.span.end;
                let span = SourceSpan::new(self.source.id(), expr.span().start, end);
                expr = Expr::Call {
                    callee: Box::new(expr),
                    args,
                    span,
                };
                continue;
            }

            break;
        }

        Ok(expr)
    }

    // Parses function call arguments.
    fn parse_call_args(&mut self) -> Result<Vec<Expr>, Diagnostic> {
        let mut args = Vec::new();
        if self.check(TokenKind::RightParen) {
            return Ok(args);
        }

        loop {
            args.push(self.parse_expr()?);
            if !self.check(TokenKind::Comma) {
                break;
            }
            self.advance();
        }

        Ok(args)
    }

    // Parses identifiers and literal expressions.
    fn parse_primary_expr(&mut self) -> Result<Expr, Diagnostic> {
        if self.is_at_end() {
            return Err(Diagnostic::expected_token(
                self.current_span(),
                "expression",
                "Expression grammar",
            ));
        }

        let token = self.advance();
        match token.kind {
            TokenKind::Identifier if token.lexeme == "true" || token.lexeme == "false" => {
                Ok(Expr::BoolLiteral {
                    value: token.lexeme == "true",
                    span: token.span,
                })
            }
            TokenKind::Identifier => Ok(Expr::Identifier(Identifier {
                name: token.lexeme,
                span: token.span,
            })),
            TokenKind::String => Ok(Expr::StringLiteral {
                value: trim_string_quotes(&token.lexeme),
                span: token.span,
            }),
            TokenKind::Int => Ok(Expr::IntLiteral {
                value: token.lexeme.parse().unwrap_or(0),
                span: token.span,
            }),
            _ => Err(Diagnostic::expected_token(
                token.span,
                "expression",
                "Expression grammar",
            )),
        }
    }

    // Parses named, generic, and function type expressions.
    fn parse_type_expr(&mut self) -> Result<TypeExpr, Diagnostic> {
        let ident = self.parse_identifier("type expression")?;
        if ident.name == "function" && self.check(TokenKind::LeftParen) {
            return self.parse_function_type_expr(ident);
        }

        let mut args = Vec::new();
        let mut end = ident.span.end;

        if self.check(TokenKind::Less) {
            self.advance();
            loop {
                args.push(self.parse_type_expr()?);
                if !self.check(TokenKind::Comma) {
                    break;
                }
                self.advance();
            }
            end = self.expect(TokenKind::Greater, "`>`")?.span.end;
        }

        Ok(TypeExpr {
            name: ident.name,
            args,
            span: SourceSpan::new(self.source.id(), ident.span.start, end),
        })
    }

    // Parses `function(...) : Return uses effect` type expressions.
    fn parse_function_type_expr(&mut self, ident: Identifier) -> Result<TypeExpr, Diagnostic> {
        let mut display = String::from("function(");
        self.expect(TokenKind::LeftParen, "`(`")?;
        if !self.check(TokenKind::RightParen) {
            loop {
                let arg = self.parse_type_expr()?;
                if display != "function(" {
                    display.push_str(", ");
                }
                display.push_str(&arg.display_name());
                if !self.check(TokenKind::Comma) {
                    break;
                }
                self.advance();
            }
        }
        self.expect(TokenKind::RightParen, "`)`")?;
        display.push(')');
        self.expect(TokenKind::Colon, "`:`")?;
        let return_type = self.parse_type_expr()?;
        display.push_str(": ");
        display.push_str(&return_type.display_name());

        let mut end = return_type.span.end;
        if self.current_kind() == Some(&TokenKind::Identifier)
            && self.current_lexeme() == Some("uses")
        {
            self.advance();
            let effect = if self.check(TokenKind::KeywordState) {
                let token = self.advance();
                Identifier {
                    name: token.lexeme,
                    span: token.span,
                }
            } else {
                self.parse_identifier("function effect")?
            };
            display.push_str(" uses ");
            display.push_str(&effect.name);
            end = effect.span.end;
        }

        Ok(TypeExpr {
            name: display,
            args: Vec::new(),
            span: SourceSpan::new(self.source.id(), ident.span.start, end),
        })
    }

    // Parses an identifier token into an AST identifier.
    fn parse_identifier(&mut self, expected: &'static str) -> Result<Identifier, Diagnostic> {
        let token = self.expect(TokenKind::Identifier, expected)?;
        Ok(Identifier {
            name: token.lexeme,
            span: token.span,
        })
    }

    // Consumes a required token kind or returns a structured parser diagnostic.
    fn expect(&mut self, kind: TokenKind, expected: &'static str) -> Result<Token, Diagnostic> {
        if self.check(kind) {
            return Ok(self.advance());
        }

        Err(Diagnostic::expected_token(
            self.current_span(),
            expected,
            "Wex syntax",
        ))
    }

    // Checks the current token kind.
    fn check(&self, kind: TokenKind) -> bool {
        self.current_kind() == Some(&kind)
    }

    // Returns the current token kind.
    fn current_kind(&self) -> Option<&TokenKind> {
        self.tokens.get(self.pos).map(|token| &token.kind)
    }

    // Peeks at a token kind by offset from the cursor.
    fn peek_kind(&self, offset: usize) -> Option<&TokenKind> {
        self.tokens.get(self.pos + offset).map(|token| &token.kind)
    }

    // Returns the current token lexeme.
    fn current_lexeme(&self) -> Option<&str> {
        self.tokens.get(self.pos).map(|token| token.lexeme.as_str())
    }

    // Returns the current token span or an EOF zero-width span.
    fn current_span(&self) -> SourceSpan {
        self.tokens
            .get(self.pos)
            .map(|token| token.span)
            .unwrap_or_else(|| {
                let end = self.previous_end();
                SourceSpan::new(self.source.id(), end, end)
            })
    }

    // Returns the previous token end offset.
    fn previous_end(&self) -> usize {
        if self.pos == 0 {
            0
        } else {
            self.tokens
                .get(self.pos - 1)
                .map(|token| token.span.end)
                .unwrap_or(0)
        }
    }

    // Consumes and returns the current token.
    fn advance(&mut self) -> Token {
        let token = self
            .tokens
            .get(self.pos)
            .expect("advance called at end")
            .clone();
        self.pos += 1;
        token
    }

    // Returns whether the cursor has consumed all tokens.
    fn is_at_end(&self) -> bool {
        self.pos >= self.tokens.len()
    }
}

// Compares token kinds through a function so style raw collection can pass references.
fn token_kind_eq(left: &TokenKind, right: &TokenKind) -> bool {
    left == right
}

// Returns the end offset for a parsed view node.
fn view_node_end(node: &ViewNode) -> usize {
    match node {
        ViewNode::Element(element) => element.span.end,
        ViewNode::Text(text) => text.span.end,
        ViewNode::Fragment(fragment) => fragment.span.end,
        ViewNode::If(if_node) => if_node.span.end,
        ViewNode::For(for_node) => for_node.span.end,
        ViewNode::Match(match_node) => match_node.span.end,
    }
}

// Raw-token collection helpers for CSS-like grammar segments.
impl Parser<'_> {
    // Collects raw source text until a token kind terminator.
    fn collect_raw_until(&mut self, end_kind: TokenKind) -> Result<String, Diagnostic> {
        let start = self.current_span().start;
        while !self.check(end_kind.clone()) {
            if self.is_at_end() {
                return Err(Diagnostic::missing_block_close(SourceSpan::new(
                    self.source.id(),
                    start,
                    self.previous_end(),
                )));
            }

            if token_kind_eq(
                self.current_kind().expect("not at end"),
                &TokenKind::RightBrace,
            ) {
                return Err(Diagnostic::invalid_style_syntax(self.current_span()));
            }

            self.advance();
        }

        let end = self.current_span().start;
        Ok(self.source.text()[start..end].trim().to_string())
    }
}

// Removes surrounding double quotes from a lexer string token.
fn trim_string_quotes(value: &str) -> String {
    value
        .strip_prefix('"')
        .and_then(|value| value.strip_suffix('"'))
        .unwrap_or(value)
        .to_string()
}

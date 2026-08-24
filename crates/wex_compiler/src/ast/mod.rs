use crate::syntax::SourceSpan;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Root syntax tree produced by the parser before name resolution or type checking.
pub struct Program {
    pub items: Vec<Item>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Top-level declarations accepted by a Wex source file.
pub enum Item {
    Import(ImportDecl),
    Seo(SeoDecl),
    Fixture(FixtureDecl),
    State(StateDecl),
    Style(StyleSheet),
    Tokens(TokenSheet),
    Type(TypeDecl),
    ClientComponent(ClientComponentDecl),
    Page(PageDecl),
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Source identifier with its original span for diagnostics and lowering.
pub struct Identifier {
    pub name: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// File or icon provider import declaration preserved before dependency loading.
pub struct ImportDecl {
    pub path: String,
    pub is_icons: bool,
    pub provider: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Static SEO metadata declaration attached to a component.
pub struct SeoDecl {
    pub component: Identifier,
    pub fields: Vec<SeoField>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Individual SEO field as written in source.
pub struct SeoField {
    pub name: Identifier,
    pub value: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Design token declarations attached to a component or page.
pub struct TokenSheet {
    pub component: Identifier,
    pub tokens: Vec<TokenDecl>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// One design token with a dotted name and raw CSS value.
pub struct TokenDecl {
    pub name: String,
    pub value: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Fixture data declaration used to validate component input schemas.
pub struct FixtureDecl {
    pub component: Identifier,
    pub target: Identifier,
    pub fields: Vec<FixtureField>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Named fixture field with a parsed fixture value.
pub struct FixtureField {
    pub name: Identifier,
    pub value: FixtureValue,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Runtime state declaration owned by a component.
pub struct StateDecl {
    pub component: Identifier,
    pub target: Identifier,
    pub type_expr: TypeExpr,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Page declaration used for the primary route-level component in a file.
pub struct PageDecl {
    pub name: Identifier,
    pub states: Vec<StateDecl>,
    pub body: ComponentBody,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Literal fixture payload accepted by schema validation.
pub enum FixtureValue {
    String(String, SourceSpan),
    Int(i64, SourceSpan),
    Bool(bool, SourceSpan),
    None(SourceSpan),
    Object(Vec<FixtureField>, SourceSpan),
    Array(Vec<FixtureValue>, SourceSpan),
}

/// Helpers for converting fixture values into stable diagnostic text.
impl FixtureValue {
    /// Returns a compact source-like representation for validation messages.
    pub fn as_string(&self) -> String {
        match self {
            Self::String(value, _) => value.clone(),
            Self::Int(value, _) => value.to_string(),
            Self::Bool(value, _) => value.to_string(),
            Self::None(_) => "None".to_string(),
            Self::Object(fields, _) => {
                let fields = fields
                    .iter()
                    .map(|field| format!("{}:{}", field.name.name, field.value.as_string()))
                    .collect::<Vec<_>>()
                    .join(",");
                format!("{{{fields}}}")
            }
            Self::Array(items, _) => {
                let items = items
                    .iter()
                    .map(Self::as_string)
                    .collect::<Vec<_>>()
                    .join(",");
                format!("[{items}]")
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Strict object or scalar-alias type declaration.
pub struct TypeDecl {
    pub name: Identifier,
    pub fields: Vec<FieldDecl>,
    pub alias: Option<TypeAliasDecl>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Field declaration inside an object type.
pub struct FieldDecl {
    pub name: Identifier,
    pub type_expr: TypeExpr,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Scalar alias declaration with validation checks.
pub struct TypeAliasDecl {
    pub base: TypeExpr,
    pub checks: Vec<TypeCheckDecl>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Declarative validation check attached to a scalar alias.
pub struct TypeCheckDecl {
    pub name: Identifier,
    pub args: Vec<TypeCheckArg>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Literal argument passed to a type validation check.
pub enum TypeCheckArg {
    String(String, SourceSpan),
    Int(i64, SourceSpan),
    Bool(bool, SourceSpan),
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Parsed type expression, including generic arguments.
pub struct TypeExpr {
    pub name: String,
    pub args: Vec<TypeExpr>,
    pub span: SourceSpan,
}

/// Formatting helpers for parsed type expressions.
impl TypeExpr {
    /// Returns the canonical display name used in diagnostics.
    pub fn display_name(&self) -> String {
        if self.args.is_empty() {
            return self.name.clone();
        }

        let args = self
            .args
            .iter()
            .map(Self::display_name)
            .collect::<Vec<_>>()
            .join(", ");
        format!("{}<{}>", self.name, args)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Client component declaration with typed parameters and body.
pub struct ClientComponentDecl {
    pub name: Identifier,
    pub params: Vec<ParamDecl>,
    pub body: ComponentBody,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Component parameter declaration.
pub struct ParamDecl {
    pub name: Identifier,
    pub type_expr: TypeExpr,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Parsed component body containing the required view and optional scoped styles.
pub struct ComponentBody {
    pub view: ViewBlock,
    pub style_scoped: Option<StyleSheet>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Minimal block shell used while parsing incomplete component bodies.
pub struct BlockShell {
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// View block containing renderable child nodes.
pub struct ViewBlock {
    pub nodes: Vec<ViewNode>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Renderable syntax nodes accepted in a view block.
pub enum ViewNode {
    Element(ElementNode),
    Text(TextNode),
    Fragment(FragmentNode),
    If(IfNode),
    For(ForNode),
    Match(MatchNode),
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HTML-like element node with checked attributes and children.
pub struct ElementNode {
    pub tag: Identifier,
    pub attributes: Vec<Attribute>,
    pub children: Vec<ViewNode>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Parsed element attribute.
pub struct Attribute {
    pub name: Identifier,
    pub value: AttributeValue,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Attribute value forms supported by the parser.
pub enum AttributeValue {
    Expr(Expr),
    InlineStyle(InlineStyleBlock),
    Tailwind(TailwindClassSet),
}

/// Span helpers for attribute value diagnostics.
impl AttributeValue {
    /// Returns the source span covering the attribute value payload.
    pub fn span(&self) -> SourceSpan {
        match self {
            Self::Expr(expr) => expr.span(),
            Self::InlineStyle(style) => style.span,
            Self::Tailwind(tailwind) => tailwind.span,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Text interpolation node inside a view block.
pub struct TextNode {
    pub value: Expr,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Fragment node that groups children without emitting an element.
pub struct FragmentNode {
    pub children: Vec<ViewNode>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Conditional view node with optional else branch.
pub struct IfNode {
    pub condition: Expr,
    pub then_branch: ViewBlock,
    pub else_branch: Option<ViewBlock>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Keyed loop node used for stable list rendering.
pub struct ForNode {
    pub binding: Identifier,
    pub iterable: Expr,
    pub key: Option<Expr>,
    pub body: ViewBlock,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Option match node used for exhaustive conditional rendering.
pub struct MatchNode {
    pub expr: Expr,
    pub arms: Vec<MatchArm>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Single branch inside a match node.
pub struct MatchArm {
    pub pattern: MatchPattern,
    pub body: ViewBlock,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Supported match patterns for Option-like values.
pub enum MatchPattern {
    Some(Identifier),
    None(SourceSpan),
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Parsed expression tree used by attributes, text, handlers, and conditions.
pub enum Expr {
    Identifier(Identifier),
    FieldAccess {
        base: Box<Expr>,
        field: Identifier,
        span: SourceSpan,
    },
    StringLiteral {
        value: String,
        span: SourceSpan,
    },
    IntLiteral {
        value: i64,
        span: SourceSpan,
    },
    BoolLiteral {
        value: bool,
        span: SourceSpan,
    },
    Call {
        callee: Box<Expr>,
        args: Vec<Expr>,
        span: SourceSpan,
    },
    Assignment {
        target: Box<Expr>,
        value: Box<Expr>,
        span: SourceSpan,
    },
    Binary {
        left: Box<Expr>,
        op: BinaryOp,
        right: Box<Expr>,
        span: SourceSpan,
    },
    HandlerLambda {
        param: Identifier,
        body: Box<Expr>,
        span: SourceSpan,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Binary operators supported in parsed expressions.
pub enum BinaryOp {
    EqualEqual,
    Plus,
    Less,
    Greater,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Scoped stylesheet attached to a component.
pub struct StyleSheet {
    pub items: Vec<StyleItem>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Top-level item inside a scoped stylesheet.
pub enum StyleItem {
    Rule(StyleRule),
    Media(MediaRule),
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// CSS rule with a selector and declarations.
pub struct StyleRule {
    pub selector: String,
    pub declarations: Vec<StyleDeclaration>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// CSS media rule containing scoped style rules.
pub struct MediaRule {
    pub query: String,
    pub rules: Vec<StyleRule>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// CSS property declaration with source span.
pub struct StyleDeclaration {
    pub property: Identifier,
    pub value: String,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Inline style block used by style attributes.
pub struct InlineStyleBlock {
    pub declarations: Vec<StyleDeclaration>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Tailwind class expression attached to an attribute.
pub struct TailwindClassSet {
    pub items: Vec<TailwindClassItem>,
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Static or conditional Tailwind class group.
pub struct TailwindClassItem {
    pub classes: String,
    pub condition: Option<Expr>,
    pub span: SourceSpan,
}

/// Span helpers for parsed expressions.
impl Expr {
    /// Returns the full source span for an expression variant.
    pub fn span(&self) -> SourceSpan {
        match self {
            Self::Identifier(identifier) => identifier.span,
            Self::FieldAccess { span, .. }
            | Self::StringLiteral { span, .. }
            | Self::IntLiteral { span, .. }
            | Self::BoolLiteral { span, .. }
            | Self::Call { span, .. }
            | Self::Assignment { span, .. }
            | Self::Binary { span, .. }
            | Self::HandlerLambda { span, .. } => *span,
        }
    }
}

/// Emits the parser AST as stable JSON for inspect tooling and golden tests.
pub fn emit_ast_json(program: &Program) -> String {
    let mut json = String::new();
    json.push('{');
    json.push_str(r#""items":["#);
    for (index, item) in program.items.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        emit_item_json(&mut json, item);
    }
    json.push_str("]}");
    json
}

// Serializes one top-level AST item into the inspect JSON stream.
fn emit_item_json(json: &mut String, item: &Item) {
    json.push('{');
    match item {
        Item::Import(import) => {
            field_str(json, "kind", "import");
            comma(json);
            field_str(json, "path", &import.path);
            if import.is_icons {
                comma(json);
                json.push_str(r#""is_icons":true"#);
                comma(json);
                field_str(json, "provider", &import.provider);
            }
        }
        Item::Seo(seo) => {
            field_str(json, "kind", "seo");
            comma(json);
            field_str(json, "component", &seo.component.name);
            comma(json);
            json.push_str(r#""fields":["#);
            for (index, field) in seo.fields.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "name", &field.name.name);
                comma(json);
                field_str(json, "value", &field.value);
                json.push('}');
            }
            json.push(']');
        }
        Item::Fixture(fixture) => {
            field_str(json, "kind", "fixture");
            comma(json);
            field_str(json, "component", &fixture.component.name);
            comma(json);
            field_str(json, "target", &fixture.target.name);
            comma(json);
            json.push_str(r#""fields":["#);
            for (index, field) in fixture.fields.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                emit_fixture_field_json(json, field);
            }
            json.push(']');
        }
        Item::State(state) => {
            field_str(json, "kind", "state");
            comma(json);
            field_str(json, "component", &state.component.name);
            comma(json);
            field_str(json, "target", &state.target.name);
            comma(json);
            field_str(json, "type_name", &state.type_expr.display_name());
        }
        Item::Style(style) => {
            field_str(json, "kind", "style");
            comma(json);
            field_bool(json, "scoped", true);
            comma(json);
            emit_style_sheet_json(json, style);
        }
        Item::Tokens(tokens) => {
            field_str(json, "kind", "tokens");
            comma(json);
            field_str(json, "component", &tokens.component.name);
            comma(json);
            json.push_str(r#""tokens":["#);
            for (index, token) in tokens.tokens.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "name", &token.name);
                comma(json);
                field_str(json, "value", &token.value);
                json.push('}');
            }
            json.push(']');
        }
        Item::Type(type_decl) => {
            field_str(json, "kind", "type");
            comma(json);
            field_str(json, "name", &type_decl.name.name);
            comma(json);
            match &type_decl.alias {
                Some(alias) => {
                    field_str(json, "shape", "alias");
                    comma(json);
                    field_str(json, "base_type", &alias.base.display_name());
                    comma(json);
                    json.push_str(r#""checks":["#);
                    for (index, check) in alias.checks.iter().enumerate() {
                        if index > 0 {
                            comma(json);
                        }
                        json.push('{');
                        field_str(json, "name", &check.name.name);
                        comma(json);
                        json.push_str(r#""args":["#);
                        for (arg_index, arg) in check.args.iter().enumerate() {
                            if arg_index > 0 {
                                comma(json);
                            }
                            match arg {
                                TypeCheckArg::String(value, _) => string_value(json, value),
                                TypeCheckArg::Int(value, _) => json.push_str(&value.to_string()),
                                TypeCheckArg::Bool(value, _) => json.push_str(&value.to_string()),
                            }
                        }
                        json.push_str("]}");
                    }
                    json.push(']');
                    comma(json);
                }
                None => {
                    field_str(json, "shape", "object");
                    comma(json);
                }
            }
            json.push_str(r#""fields":["#);
            for (index, field) in type_decl.fields.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "name", &field.name.name);
                comma(json);
                field_str(json, "type_name", &field.type_expr.display_name());
                json.push('}');
            }
            json.push(']');
        }
        Item::ClientComponent(component) => {
            field_str(json, "kind", "client_component");
            comma(json);
            field_str(json, "name", &component.name.name);
            comma(json);
            json.push_str(r#""params":["#);
            for (index, param) in component.params.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "name", &param.name.name);
                comma(json);
                field_str(json, "type_name", &param.type_expr.display_name());
                json.push('}');
            }
            json.push(']');
            comma(json);
            field_bool(
                json,
                "has_style_scoped",
                component.body.style_scoped.is_some(),
            );
            comma(json);
            json.push_str(r#""view_nodes":["#);
            for (index, node) in component.body.view.nodes.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                emit_view_node_json(json, node);
            }
            json.push(']');
            if let Some(style_scoped) = &component.body.style_scoped {
                comma(json);
                emit_style_sheet_json(json, style_scoped);
            }
        }
        Item::Page(page) => {
            field_str(json, "kind", "page");
            comma(json);
            field_str(json, "name", &page.name.name);
            comma(json);
            json.push_str(r#""states":["#);
            for (index, state) in page.states.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "target", &state.target.name);
                comma(json);
                field_str(json, "type_name", &state.type_expr.display_name());
                json.push('}');
            }
            json.push(']');
            comma(json);
            field_bool(json, "has_style_scoped", page.body.style_scoped.is_some());
            comma(json);
            json.push_str(r#""view_nodes":["#);
            for (index, node) in page.body.view.nodes.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                emit_view_node_json(json, node);
            }
            json.push(']');
            if let Some(style_scoped) = &page.body.style_scoped {
                comma(json);
                emit_style_sheet_json(json, style_scoped);
            }
        }
    }
    json.push('}');
}

// Emits fixture fields with both compact and structured value forms for tests.
fn emit_fixture_field_json(json: &mut String, field: &FixtureField) {
    json.push('{');
    field_str(json, "name", &field.name.name);
    comma(json);
    field_str(json, "value", &field.value.as_string());
    comma(json);
    emit_fixture_value_json(json, "value_node", &field.value);
    json.push('}');
}

// Emits a fixture value subtree while preserving the caller-selected field name.
fn emit_fixture_value_json(json: &mut String, name: &str, value: &FixtureValue) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    match value {
        FixtureValue::String(text, _) => {
            json.push('{');
            field_str(json, "kind", "string");
            comma(json);
            field_str(json, "value", text);
            json.push('}');
        }
        FixtureValue::Int(value, _) => {
            json.push_str(&format!(r#"{{"kind":"int","value":{value}}}"#));
        }
        FixtureValue::Bool(value, _) => {
            json.push_str(&format!(r#"{{"kind":"bool","value":{value}}}"#));
        }
        FixtureValue::None(_) => {
            json.push_str(r#"{"kind":"none"}"#);
        }
        FixtureValue::Object(fields, _) => {
            json.push_str(r#"{"kind":"object","fields":["#);
            for (index, field) in fields.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                emit_fixture_field_json(json, field);
            }
            json.push_str("]}");
        }
        FixtureValue::Array(items, _) => {
            json.push_str(r#"{"kind":"array","items":["#);
            for (index, item) in items.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                emit_fixture_value_json(json, "item", item);
            }
            json.push_str("]}");
        }
    }
}

// Emits a compact view-node summary for parser inspect output.
fn emit_view_node_json(json: &mut String, node: &ViewNode) {
    json.push('{');
    match node {
        ViewNode::Element(element) => {
            field_str(json, "kind", "element");
            comma(json);
            field_str(json, "tag", &element.tag.name);
            comma(json);
            json.push_str(r#""attributes":["#);
            for (index, attr) in element.attributes.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "name", &attr.name.name);
                comma(json);
                field_str(json, "value_kind", attribute_value_kind(&attr.value));
                json.push('}');
            }
            json.push(']');
            comma(json);
            emit_children_json(json, &element.children);
        }
        ViewNode::Text(text) => {
            field_str(json, "kind", "text");
            comma(json);
            field_str(json, "expr_kind", expr_kind(&text.value));
        }
        ViewNode::Fragment(fragment) => {
            field_str(json, "kind", "fragment");
            comma(json);
            emit_children_json(json, &fragment.children);
        }
        ViewNode::If(if_node) => {
            field_str(json, "kind", "if");
            comma(json);
            field_str(json, "condition_kind", expr_kind(&if_node.condition));
            comma(json);
            field_u32(
                json,
                "then_node_count",
                if_node.then_branch.nodes.len() as u32,
            );
            comma(json);
            field_u32(
                json,
                "else_node_count",
                if_node
                    .else_branch
                    .as_ref()
                    .map(|branch| branch.nodes.len())
                    .unwrap_or_default() as u32,
            );
        }
        ViewNode::For(for_node) => {
            field_str(json, "kind", "for");
            comma(json);
            field_str(json, "binding", &for_node.binding.name);
            comma(json);
            field_str(json, "iterable_kind", expr_kind(&for_node.iterable));
            comma(json);
            match &for_node.key {
                Some(key) => field_str(json, "key_kind", expr_kind(key)),
                None => json.push_str(r#""key_kind":null"#),
            }
        }
        ViewNode::Match(match_node) => {
            field_str(json, "kind", "match");
            comma(json);
            field_str(json, "expr_kind", expr_kind(&match_node.expr));
            comma(json);
            field_u32(json, "arm_count", match_node.arms.len() as u32);
        }
    }
    json.push('}');
}

// Emits child view nodes with stable array ordering.
fn emit_children_json(json: &mut String, children: &[ViewNode]) {
    json.push_str(r#""children":["#);
    for (index, child) in children.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        emit_view_node_json(json, child);
    }
    json.push(']');
}

// Emits scoped stylesheet structure without expanding full CSS text.
fn emit_style_sheet_json(json: &mut String, style: &StyleSheet) {
    json.push_str(r#""style_scoped":["#);
    for (index, item) in style.items.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        match item {
            StyleItem::Rule(rule) => {
                field_str(json, "kind", "rule");
                comma(json);
                field_str(json, "selector", &rule.selector);
                comma(json);
                field_u32(json, "declaration_count", rule.declarations.len() as u32);
            }
            StyleItem::Media(media) => {
                field_str(json, "kind", "media");
                comma(json);
                field_str(json, "query", &media.query);
                comma(json);
                field_u32(json, "rule_count", media.rules.len() as u32);
            }
        }
        json.push('}');
    }
    json.push(']');
}

// Classifies attribute values for compact AST JSON.
fn attribute_value_kind(value: &AttributeValue) -> &'static str {
    match value {
        AttributeValue::Expr(Expr::HandlerLambda { .. }) => "handler_lambda",
        AttributeValue::Expr(_) => "expr",
        AttributeValue::InlineStyle(_) => "inline_style",
        AttributeValue::Tailwind(_) => "tailwind",
    }
}

// Classifies expression variants for compact AST JSON.
fn expr_kind(expr: &Expr) -> &'static str {
    match expr {
        Expr::Identifier(_) => "identifier",
        Expr::FieldAccess { .. } => "field_access",
        Expr::StringLiteral { .. } => "string_literal",
        Expr::IntLiteral { .. } => "int_literal",
        Expr::BoolLiteral { .. } => "bool_literal",
        Expr::Call { .. } => "call",
        Expr::Assignment { .. } => "assignment",
        Expr::Binary { .. } => "binary",
        Expr::HandlerLambda { .. } => "handler_lambda",
    }
}

// Emits a JSON string field without allocating an intermediate object.
fn field_str(json: &mut String, name: &str, value: &str) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    string_value(json, value);
}

// Emits a JSON boolean field without using serde for the inspect path.
fn field_bool(json: &mut String, name: &str, value: bool) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(if value { "true" } else { "false" });
}

// Emits a JSON u32 field for count metadata.
fn field_u32(json: &mut String, name: &str, value: u32) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(&value.to_string());
}

// Escapes string values for stable hand-written JSON output.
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

// Keeps comma insertion explicit at each JSON callsite.
fn comma(json: &mut String) {
    json.push(',');
}

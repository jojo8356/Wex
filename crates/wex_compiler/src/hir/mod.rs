use crate::{
    ast::{
        Attribute, AttributeValue, ElementNode, Expr, ForNode, FragmentNode, IfNode, Item,
        MatchNode, Program, StyleSheet, TokenDecl, ViewBlock, ViewNode,
    },
    syntax::SourceSpan,
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// High-level intermediate representation for one parsed Wex program.
pub struct HirProgram {
    /// Type declarations visible to later semantic passes.
    pub types: Vec<HirTypeDecl>,
    /// State declarations collected from the program.
    pub states: Vec<HirStateDecl>,
    /// SEO declarations grouped by component target.
    pub seo: Vec<HirSeoDecl>,
    /// Design token sheets grouped by component target.
    pub tokens: Vec<HirTokenSheet>,
    /// Fixture declarations used by compile-time validation and examples.
    pub fixtures: Vec<HirFixtureDecl>,
    /// Client components lowered into HIR view nodes.
    pub components: Vec<HirComponent>,
    /// Source span covering the input program.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HIR type declaration, either object-shaped or scalar alias-shaped.
pub struct HirTypeDecl {
    /// Type name.
    pub name: String,
    /// Object fields when this is an object type.
    pub fields: Vec<HirFieldDecl>,
    /// Scalar alias metadata when this is an alias.
    pub alias: Option<HirTypeAliasDecl>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Field declared on an object type.
pub struct HirFieldDecl {
    /// Field name.
    pub name: String,
    /// Display name of the field type.
    pub type_name: String,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Scalar alias declaration and its validation checks.
pub struct HirTypeAliasDecl {
    /// Base scalar type display name.
    pub base_type: String,
    /// Checks attached to the alias.
    pub checks: Vec<HirTypeCheckDecl>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Validation check attached to a scalar alias.
pub struct HirTypeCheckDecl {
    /// Check name.
    pub name: String,
    /// Literal check arguments.
    pub args: Vec<HirTypeCheckArg>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Literal argument accepted by HIR type checks.
pub enum HirTypeCheckArg {
    /// String check argument.
    String(String),
    /// Integer check argument.
    Int(i64),
    /// Boolean check argument.
    Bool(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// State declaration after AST lowering.
pub struct HirStateDecl {
    /// Component owning the state.
    pub component: String,
    /// State binding name.
    pub target: String,
    /// State type display name.
    pub type_name: String,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Fixture declaration targeting a component input or state.
pub struct HirFixtureDecl {
    /// Component targeted by the fixture.
    pub component: String,
    /// Fixture target name.
    pub target: String,
    /// Top-level fixture fields.
    pub fields: Vec<HirFixtureField>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Object field contained in a fixture value.
pub struct HirFixtureField {
    /// Field name.
    pub name: String,
    /// Scalar string representation of the field value.
    pub value: String,
    /// Fixture value kind.
    pub value_kind: HirFixtureValueKind,
    /// Nested object fields.
    pub fields: Vec<HirFixtureField>,
    /// Nested array items.
    pub items: Vec<HirFixtureValue>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Kind of fixture value preserved in HIR.
pub enum HirFixtureValueKind {
    /// String literal value.
    String,
    /// Integer literal value.
    Int,
    /// Boolean literal value.
    Bool,
    /// Explicit Option none value.
    None,
    /// Object value.
    Object,
    /// Array value.
    Array,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Fixture value node that can represent scalars, objects, or arrays.
pub struct HirFixtureValue {
    /// Scalar string representation of the value.
    pub value: String,
    /// Fixture value kind.
    pub value_kind: HirFixtureValueKind,
    /// Nested object fields.
    pub fields: Vec<HirFixtureField>,
    /// Nested array items.
    pub items: Vec<HirFixtureValue>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// SEO declaration after AST lowering.
pub struct HirSeoDecl {
    /// Component targeted by SEO metadata.
    pub component: String,
    /// SEO fields.
    pub fields: Vec<HirSeoField>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// One SEO metadata field.
pub struct HirSeoField {
    /// Field name.
    pub name: String,
    /// Field value.
    pub value: String,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HIR design token sheet attached to a component target.
pub struct HirTokenSheet {
    /// Component targeted by this token sheet.
    pub component: String,
    /// Token declarations.
    pub tokens: Vec<TokenDecl>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Client component after AST-to-HIR lowering.
pub struct HirComponent {
    /// Component name.
    pub name: String,
    /// Component parameters.
    pub params: Vec<HirParam>,
    /// Lowered root view node.
    pub view: HirViewNode,
    /// Optional scoped style sheet.
    pub style_scoped: Option<StyleSheet>,
    /// Design tokens visible to this component.
    pub tokens: Vec<TokenDecl>,
    /// Handler facts collected from the view tree.
    pub handlers: Vec<HirHandlerFact>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Component parameter after lowering.
pub struct HirParam {
    /// Parameter name.
    pub name: String,
    /// Parameter type display name.
    pub type_name: String,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Event handler fact collected from a HIR view tree.
pub struct HirHandlerFact {
    /// Event attribute name.
    pub event_name: String,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HIR view node variants used by later semantic and emission passes.
pub enum HirViewNode {
    /// HTML element node.
    Element(HirElementNode),
    /// Text node.
    Text(HirTextNode),
    /// Fragment node.
    Fragment(HirFragmentNode),
    /// Conditional node.
    If(HirIfNode),
    /// Repeated node.
    For(HirForNode),
    /// Option match node.
    Match(HirMatchNode),
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HIR HTML element node.
pub struct HirElementNode {
    /// Element tag name.
    pub tag: String,
    /// Element attributes.
    pub attributes: Vec<Attribute>,
    /// Child view nodes.
    pub children: Vec<HirViewNode>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HIR text node storing its source expression.
pub struct HirTextNode {
    /// Text expression.
    pub value: Expr,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HIR fragment node.
pub struct HirFragmentNode {
    /// Child view nodes.
    pub children: Vec<HirViewNode>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HIR conditional view node.
pub struct HirIfNode {
    /// Boolean condition expression.
    pub condition: Expr,
    /// Branch rendered when the condition is true.
    pub then_branch: HirFragmentNode,
    /// Optional branch rendered when the condition is false.
    pub else_branch: Option<HirFragmentNode>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HIR keyed loop view node.
pub struct HirForNode {
    /// Row binding identifier.
    pub binding: crate::ast::Identifier,
    /// Iterable expression.
    pub iterable: Expr,
    /// Optional stable key expression.
    pub key: Option<Expr>,
    /// Loop body fragment.
    pub body: HirFragmentNode,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// HIR match node for option-style branching.
pub struct HirMatchNode {
    /// Matched expression.
    pub expr: Expr,
    /// Match arms.
    pub arms: Vec<HirMatchArm>,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// One HIR match arm.
pub struct HirMatchArm {
    /// Match pattern.
    pub pattern: crate::ast::MatchPattern,
    /// Arm body fragment.
    pub body: HirFragmentNode,
    /// Source span for diagnostics.
    pub span: SourceSpan,
}

/// Lowers the parsed AST program into the HIR consumed by later passes.
pub fn lower_program_to_hir(program: &Program) -> HirProgram {
    let mut types = Vec::new();
    let mut states = Vec::new();
    let mut seo = Vec::new();
    let tokens = program
        .items
        .iter()
        .filter_map(|item| {
            if let Item::Tokens(token_sheet) = item {
                Some(HirTokenSheet {
                    component: token_sheet.component.name.clone(),
                    tokens: token_sheet.tokens.clone(),
                    span: token_sheet.span,
                })
            } else {
                None
            }
        })
        .collect::<Vec<_>>();
    let mut fixtures = Vec::new();
    let mut components = Vec::new();

    for item in &program.items {
        match item {
            Item::Import(_) => {}
            Item::Seo(seo_decl) => {
                seo.push(HirSeoDecl {
                    component: seo_decl.component.name.clone(),
                    fields: seo_decl
                        .fields
                        .iter()
                        .map(|field| HirSeoField {
                            name: field.name.name.clone(),
                            value: field.value.clone(),
                            span: field.span,
                        })
                        .collect(),
                    span: seo_decl.span,
                });
            }
            Item::Fixture(fixture) => {
                fixtures.push(HirFixtureDecl {
                    component: fixture.component.name.clone(),
                    target: fixture.target.name.clone(),
                    fields: fixture.fields.iter().map(lower_fixture_field).collect(),
                    span: fixture.span,
                });
            }
            Item::State(state) => {
                states.push(HirStateDecl {
                    component: state.component.name.clone(),
                    target: state.target.name.clone(),
                    type_name: state.type_expr.display_name(),
                    span: state.span,
                });
            }
            Item::Style(_) => {}
            Item::Tokens(_) => {}
            Item::Type(type_decl) => {
                types.push(HirTypeDecl {
                    name: type_decl.name.name.clone(),
                    fields: type_decl
                        .fields
                        .iter()
                        .map(|field| HirFieldDecl {
                            name: field.name.name.clone(),
                            type_name: field.type_expr.display_name(),
                            span: field.span,
                        })
                        .collect(),
                    alias: type_decl.alias.as_ref().map(|alias| HirTypeAliasDecl {
                        base_type: alias.base.display_name(),
                        checks: alias
                            .checks
                            .iter()
                            .map(|check| HirTypeCheckDecl {
                                name: check.name.name.clone(),
                                args: check
                                    .args
                                    .iter()
                                    .map(|arg| match arg {
                                        crate::ast::TypeCheckArg::String(value, _) => {
                                            HirTypeCheckArg::String(value.clone())
                                        }
                                        crate::ast::TypeCheckArg::Int(value, _) => {
                                            HirTypeCheckArg::Int(*value)
                                        }
                                        crate::ast::TypeCheckArg::Bool(value, _) => {
                                            HirTypeCheckArg::Bool(*value)
                                        }
                                    })
                                    .collect(),
                                span: check.span,
                            })
                            .collect(),
                    }),
                    span: type_decl.span,
                });
            }
            Item::ClientComponent(component) => {
                let view = lower_view_block_to_fragment(&component.body.view);
                components.push(HirComponent {
                    name: component.name.name.clone(),
                    params: component
                        .params
                        .iter()
                        .map(|param| HirParam {
                            name: param.name.name.clone(),
                            type_name: param.type_expr.display_name(),
                            span: param.span,
                        })
                        .collect(),
                    handlers: collect_handler_facts(&view),
                    view: HirViewNode::Fragment(view),
                    style_scoped: component.body.style_scoped.clone(),
                    tokens: component_tokens(&tokens, &component.name.name),
                    span: component.span,
                });
            }
            Item::Page(page) => {
                for state in &page.states {
                    states.push(HirStateDecl {
                        component: page.name.name.clone(),
                        target: state.target.name.clone(),
                        type_name: state.type_expr.display_name(),
                        span: state.span,
                    });
                }
                let view = lower_view_block_to_fragment(&page.body.view);
                components.push(HirComponent {
                    name: page.name.name.clone(),
                    params: Vec::new(),
                    handlers: collect_handler_facts(&view),
                    view: HirViewNode::Fragment(view),
                    style_scoped: page.body.style_scoped.clone(),
                    tokens: component_tokens(&tokens, &page.name.name),
                    span: page.span,
                });
            }
        }
    }

    HirProgram {
        types,
        states,
        seo,
        tokens,
        fixtures,
        components,
        span: program.span,
    }
}

// Returns all tokens targeted at one component in source order.
fn component_tokens(tokens: &[HirTokenSheet], component: &str) -> Vec<TokenDecl> {
    tokens
        .iter()
        .filter(|sheet| sheet.component == component)
        .flat_map(|sheet| sheet.tokens.iter().cloned())
        .collect()
}

/// Serializes a HIR program as compact JSON for compiler artifacts.
pub fn emit_hir_json(hir: &HirProgram) -> String {
    let mut json = String::new();
    json.push('{');
    json.push_str(r#""types":["#);
    for (index, type_decl) in hir.types.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "name", &type_decl.name);
        comma(&mut json);
        match &type_decl.alias {
            Some(alias) => {
                field_str(&mut json, "shape", "alias");
                comma(&mut json);
                field_str(&mut json, "base_type", &alias.base_type);
                comma(&mut json);
                json.push_str(r#""checks":["#);
                for (check_index, check) in alias.checks.iter().enumerate() {
                    if check_index > 0 {
                        comma(&mut json);
                    }
                    json.push('{');
                    field_str(&mut json, "name", &check.name);
                    comma(&mut json);
                    json.push_str(r#""args":["#);
                    for (arg_index, arg) in check.args.iter().enumerate() {
                        if arg_index > 0 {
                            comma(&mut json);
                        }
                        match arg {
                            HirTypeCheckArg::String(value) => string_value(&mut json, value),
                            HirTypeCheckArg::Int(value) => json.push_str(&value.to_string()),
                            HirTypeCheckArg::Bool(value) => json.push_str(&value.to_string()),
                        }
                    }
                    json.push_str("]}");
                }
                json.push(']');
                comma(&mut json);
            }
            None => {
                field_str(&mut json, "shape", "object");
                comma(&mut json);
            }
        }
        json.push_str(r#""fields":["#);
        for (field_index, field) in type_decl.fields.iter().enumerate() {
            if field_index > 0 {
                comma(&mut json);
            }
            json.push('{');
            field_str(&mut json, "name", &field.name);
            comma(&mut json);
            field_str(&mut json, "type_name", &field.type_name);
            json.push('}');
        }
        json.push_str("]}");
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""states":["#);
    for (index, state) in hir.states.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "component", &state.component);
        comma(&mut json);
        field_str(&mut json, "target", &state.target);
        comma(&mut json);
        field_str(&mut json, "type_name", &state.type_name);
        json.push('}');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""seo":["#);
    for (index, seo) in hir.seo.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "component", &seo.component);
        comma(&mut json);
        json.push_str(r#""fields":["#);
        for (field_index, field) in seo.fields.iter().enumerate() {
            if field_index > 0 {
                comma(&mut json);
            }
            json.push('{');
            field_str(&mut json, "name", &field.name);
            comma(&mut json);
            field_str(&mut json, "value", &field.value);
            json.push('}');
        }
        json.push_str("]}");
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""fixtures":["#);
    for (index, fixture) in hir.fixtures.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "component", &fixture.component);
        comma(&mut json);
        field_str(&mut json, "target", &fixture.target);
        comma(&mut json);
        json.push_str(r#""fields":["#);
        for (field_index, field) in fixture.fields.iter().enumerate() {
            if field_index > 0 {
                comma(&mut json);
            }
            emit_fixture_field_json(&mut json, field);
        }
        json.push_str("]}");
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""components":["#);
    for (index, component) in hir.components.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        emit_component_json(&mut json, component);
    }
    json.push_str("]}");
    json
}

// Lowers one AST fixture field into a HIR fixture field.
fn lower_fixture_field(field: &crate::ast::FixtureField) -> HirFixtureField {
    let value = lower_fixture_value(&field.value);
    HirFixtureField {
        name: field.name.name.clone(),
        value: value.value,
        value_kind: value.value_kind,
        fields: value.fields,
        items: value.items,
        span: field.span,
    }
}

// Lowers fixture scalar, object, and array values into HIR.
fn lower_fixture_value(value: &crate::ast::FixtureValue) -> HirFixtureValue {
    match value {
        crate::ast::FixtureValue::String(text, span) => HirFixtureValue {
            value: text.clone(),
            value_kind: HirFixtureValueKind::String,
            fields: Vec::new(),
            items: Vec::new(),
            span: *span,
        },
        crate::ast::FixtureValue::Int(value, span) => HirFixtureValue {
            value: value.to_string(),
            value_kind: HirFixtureValueKind::Int,
            fields: Vec::new(),
            items: Vec::new(),
            span: *span,
        },
        crate::ast::FixtureValue::Bool(value, span) => HirFixtureValue {
            value: value.to_string(),
            value_kind: HirFixtureValueKind::Bool,
            fields: Vec::new(),
            items: Vec::new(),
            span: *span,
        },
        crate::ast::FixtureValue::None(span) => HirFixtureValue {
            value: "None".to_string(),
            value_kind: HirFixtureValueKind::None,
            fields: Vec::new(),
            items: Vec::new(),
            span: *span,
        },
        crate::ast::FixtureValue::Object(fields, span) => HirFixtureValue {
            value: value.as_string(),
            value_kind: HirFixtureValueKind::Object,
            fields: fields.iter().map(lower_fixture_field).collect(),
            items: Vec::new(),
            span: *span,
        },
        crate::ast::FixtureValue::Array(items, span) => HirFixtureValue {
            value: value.as_string(),
            value_kind: HirFixtureValueKind::Array,
            fields: Vec::new(),
            items: items.iter().map(lower_fixture_value).collect(),
            span: *span,
        },
    }
}

// Appends a HIR fixture field as JSON.
fn emit_fixture_field_json(json: &mut String, field: &HirFixtureField) {
    json.push('{');
    field_str(json, "name", &field.name);
    comma(json);
    field_str(json, "value", &field.value);
    comma(json);
    emit_fixture_value_json(
        json,
        "value_node",
        &HirFixtureValue {
            value: field.value.clone(),
            value_kind: field.value_kind.clone(),
            fields: field.fields.clone(),
            items: field.items.clone(),
            span: field.span,
        },
    );
    json.push('}');
}

// Appends a HIR fixture value as JSON under the provided field name.
fn emit_fixture_value_json(json: &mut String, name: &str, value: &HirFixtureValue) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    match value.value_kind {
        HirFixtureValueKind::String => {
            json.push('{');
            field_str(json, "kind", "string");
            comma(json);
            field_str(json, "value", &value.value);
            json.push('}');
        }
        HirFixtureValueKind::Int => {
            json.push_str(&format!(r#"{{"kind":"int","value":{}}}"#, value.value));
        }
        HirFixtureValueKind::Bool => {
            json.push_str(&format!(r#"{{"kind":"bool","value":{}}}"#, value.value));
        }
        HirFixtureValueKind::None => {
            json.push_str(r#"{"kind":"none"}"#);
        }
        HirFixtureValueKind::Object => {
            json.push_str(r#"{"kind":"object","fields":["#);
            for (index, field) in value.fields.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                emit_fixture_field_json(json, field);
            }
            json.push_str("]}");
        }
        HirFixtureValueKind::Array => {
            json.push_str(r#"{"kind":"array","items":["#);
            for (index, item) in value.items.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                emit_fixture_value_json(json, "item", item);
            }
            json.push_str("]}");
        }
    }
}

// Appends a HIR component as JSON.
fn emit_component_json(json: &mut String, component: &HirComponent) {
    json.push('{');
    field_str(json, "name", &component.name);
    comma(json);
    json.push_str(r#""params":["#);
    for (index, param) in component.params.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "name", &param.name);
        comma(json);
        field_str(json, "type_name", &param.type_name);
        json.push('}');
    }
    json.push(']');
    comma(json);
    json.push_str(r#""handlers":["#);
    for (index, handler) in component.handlers.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "event_name", &handler.event_name);
        json.push('}');
    }
    json.push(']');
    comma(json);
    field_bool(json, "has_style_scoped", component.style_scoped.is_some());
    comma(json);
    json.push_str(r#""view":"#);
    emit_view_node_json(json, &component.view);
    json.push('}');
}

// Appends a HIR view node as JSON.
fn emit_view_node_json(json: &mut String, node: &HirViewNode) {
    json.push('{');
    match node {
        HirViewNode::Element(element) => {
            field_str(json, "kind", "element");
            comma(json);
            field_str(json, "tag", &element.tag);
            comma(json);
            json.push_str(r#""attributes":["#);
            for (index, attribute) in element.attributes.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "name", &attribute.name.name);
                comma(json);
                field_str(json, "value_kind", attribute_value_kind(&attribute.value));
                json.push('}');
            }
            json.push(']');
            comma(json);
            emit_children_json(json, &element.children);
        }
        HirViewNode::Text(text) => {
            field_str(json, "kind", "text");
            comma(json);
            field_str(json, "expr_kind", expr_kind(&text.value));
        }
        HirViewNode::Fragment(fragment) => {
            field_str(json, "kind", "fragment");
            comma(json);
            emit_children_json(json, &fragment.children);
        }
        HirViewNode::If(if_node) => {
            field_str(json, "kind", "if");
            comma(json);
            field_str(json, "condition_kind", expr_kind(&if_node.condition));
            comma(json);
            json.push_str(r#""then":"#);
            emit_fragment_json(json, &if_node.then_branch);
            if let Some(else_branch) = &if_node.else_branch {
                comma(json);
                json.push_str(r#""else":"#);
                emit_fragment_json(json, else_branch);
            }
        }
        HirViewNode::For(for_node) => {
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
            comma(json);
            json.push_str(r#""body":"#);
            emit_fragment_json(json, &for_node.body);
        }
        HirViewNode::Match(match_node) => {
            field_str(json, "kind", "match");
            comma(json);
            field_str(json, "expr_kind", expr_kind(&match_node.expr));
            comma(json);
            json.push_str(r#""arms":["#);
            for (index, arm) in match_node.arms.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "pattern", match_pattern_name(&arm.pattern));
                comma(json);
                json.push_str(r#""body":"#);
                emit_fragment_json(json, &arm.body);
                json.push('}');
            }
            json.push(']');
        }
    }
    json.push('}');
}

// Appends a HIR fragment as JSON.
fn emit_fragment_json(json: &mut String, fragment: &HirFragmentNode) {
    json.push('{');
    field_str(json, "kind", "fragment");
    comma(json);
    emit_children_json(json, &fragment.children);
    json.push('}');
}

// Appends a JSON children array for HIR view nodes.
fn emit_children_json(json: &mut String, children: &[HirViewNode]) {
    json.push_str(r#""children":["#);
    for (index, child) in children.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        emit_view_node_json(json, child);
    }
    json.push(']');
}

// Names the artifact kind for a HIR attribute value.
fn attribute_value_kind(value: &AttributeValue) -> &'static str {
    match value {
        AttributeValue::Expr(Expr::HandlerLambda { .. }) => "handler_lambda",
        AttributeValue::Expr(_) => "expr",
        AttributeValue::InlineStyle(_) => "inline_style",
        AttributeValue::Tailwind(_) => "tailwind",
    }
}

// Names the artifact kind for an expression stored in HIR.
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

// Names the artifact kind for a match pattern.
fn match_pattern_name(pattern: &crate::ast::MatchPattern) -> &'static str {
    match pattern {
        crate::ast::MatchPattern::Some(_) => "some",
        crate::ast::MatchPattern::None(_) => "none",
    }
}

// Lowers a view block into a HIR fragment.
fn lower_view_block_to_fragment(block: &ViewBlock) -> HirFragmentNode {
    HirFragmentNode {
        children: block.nodes.iter().map(lower_view_node).collect(),
        span: block.span,
    }
}

// Dispatches AST view node lowering by node kind.
fn lower_view_node(node: &ViewNode) -> HirViewNode {
    match node {
        ViewNode::Element(element) => HirViewNode::Element(lower_element(element)),
        ViewNode::Text(text) => HirViewNode::Text(HirTextNode {
            value: text.value.clone(),
            span: text.span,
        }),
        ViewNode::Fragment(fragment) => HirViewNode::Fragment(lower_fragment(fragment)),
        ViewNode::If(if_node) => HirViewNode::If(lower_if(if_node)),
        ViewNode::For(for_node) => HirViewNode::For(lower_for(for_node)),
        ViewNode::Match(match_node) => HirViewNode::Match(lower_match(match_node)),
    }
}

// Lowers an AST element node into HIR.
fn lower_element(element: &ElementNode) -> HirElementNode {
    HirElementNode {
        tag: element.tag.name.clone(),
        attributes: element.attributes.clone(),
        children: element.children.iter().map(lower_view_node).collect(),
        span: element.span,
    }
}

// Lowers an AST fragment node into HIR.
fn lower_fragment(fragment: &FragmentNode) -> HirFragmentNode {
    HirFragmentNode {
        children: fragment.children.iter().map(lower_view_node).collect(),
        span: fragment.span,
    }
}

// Lowers an AST conditional node into HIR.
fn lower_if(if_node: &IfNode) -> HirIfNode {
    HirIfNode {
        condition: if_node.condition.clone(),
        then_branch: lower_view_block_to_fragment(&if_node.then_branch),
        else_branch: if_node
            .else_branch
            .as_ref()
            .map(lower_view_block_to_fragment),
        span: if_node.span,
    }
}

// Lowers an AST loop node into HIR.
fn lower_for(for_node: &ForNode) -> HirForNode {
    HirForNode {
        binding: for_node.binding.clone(),
        iterable: for_node.iterable.clone(),
        key: for_node.key.clone(),
        body: lower_view_block_to_fragment(&for_node.body),
        span: for_node.span,
    }
}

// Lowers an AST match node into HIR.
fn lower_match(match_node: &MatchNode) -> HirMatchNode {
    HirMatchNode {
        expr: match_node.expr.clone(),
        arms: match_node
            .arms
            .iter()
            .map(|arm| HirMatchArm {
                pattern: arm.pattern.clone(),
                body: lower_view_block_to_fragment(&arm.body),
                span: arm.span,
            })
            .collect(),
        span: match_node.span,
    }
}

// Collects event handler facts from a component root fragment.
fn collect_handler_facts(root: &HirFragmentNode) -> Vec<HirHandlerFact> {
    let mut handlers = Vec::new();
    for child in &root.children {
        collect_handler_facts_from_node(child, &mut handlers);
    }
    handlers
}

// Recursively collects event handler facts from one HIR view node.
fn collect_handler_facts_from_node(node: &HirViewNode, handlers: &mut Vec<HirHandlerFact>) {
    match node {
        HirViewNode::Element(element) => {
            for attribute in &element.attributes {
                if attribute.name.name.starts_with("on")
                    && matches!(
                        attribute.value,
                        AttributeValue::Expr(Expr::HandlerLambda { .. })
                    )
                {
                    handlers.push(HirHandlerFact {
                        event_name: attribute.name.name.clone(),
                        span: attribute.span,
                    });
                }
            }
            for child in &element.children {
                collect_handler_facts_from_node(child, handlers);
            }
        }
        HirViewNode::Fragment(fragment) => {
            for child in &fragment.children {
                collect_handler_facts_from_node(child, handlers);
            }
        }
        HirViewNode::If(if_node) => {
            for child in &if_node.then_branch.children {
                collect_handler_facts_from_node(child, handlers);
            }
            if let Some(else_branch) = &if_node.else_branch {
                for child in &else_branch.children {
                    collect_handler_facts_from_node(child, handlers);
                }
            }
        }
        HirViewNode::For(for_node) => {
            for child in &for_node.body.children {
                collect_handler_facts_from_node(child, handlers);
            }
        }
        HirViewNode::Match(match_node) => {
            for arm in &match_node.arms {
                for child in &arm.body.children {
                    collect_handler_facts_from_node(child, handlers);
                }
            }
        }
        HirViewNode::Text(_) => {}
    }
}

// Appends a JSON string field name and escaped string value.
fn field_str(json: &mut String, name: &str, value: &str) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    string_value(json, value);
}

// Appends a JSON boolean field name and value.
fn field_bool(json: &mut String, name: &str, value: bool) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(if value { "true" } else { "false" });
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

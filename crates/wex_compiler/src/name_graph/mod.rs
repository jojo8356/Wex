use std::collections::BTreeSet;

use crate::{
    hir::{HirComponent, HirProgram, HirTypeDecl, HirViewNode},
    syntax::SourceSpan,
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Collected names used by semantic checks and inspection artifacts.
pub struct NameGraph {
    /// Type declarations and their fields or aliases.
    pub types: Vec<TypeNameEntry>,
    /// Component declarations and their scoped names.
    pub components: Vec<ComponentNameEntry>,
    /// Import paths reserved for future multi-file graph resolution.
    pub imports: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Named symbol with optional type information and source span.
pub struct NameEntry {
    /// Symbol name.
    pub name: String,
    /// Optional type attached to the symbol.
    pub type_name: Option<String>,
    /// Source span where the symbol was declared.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Type declaration entry in the name graph.
pub struct TypeNameEntry {
    /// Type name.
    pub name: String,
    /// Object fields declared on the type.
    pub fields: Vec<FieldNameEntry>,
    /// Scalar alias metadata when the type is an alias.
    pub alias: Option<TypeAliasNameEntry>,
    /// Source span where the type was declared.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Field entry declared inside an object type.
pub struct FieldNameEntry {
    /// Field name.
    pub name: String,
    /// Field type display name.
    pub type_name: String,
    /// Source span where the field was declared.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Scalar alias entry in the name graph.
pub struct TypeAliasNameEntry {
    /// Base type display name.
    pub base_type: String,
    /// Checks attached to the alias.
    pub checks: Vec<TypeCheckNameEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Type check entry attached to a scalar alias.
pub struct TypeCheckNameEntry {
    /// Check name.
    pub name: String,
    /// Literal check arguments.
    pub args: Vec<TypeCheckArgNameEntry>,
    /// Source span where the check was declared.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Literal argument stored in a type-check name entry.
pub enum TypeCheckArgNameEntry {
    /// String argument.
    String(String),
    /// Integer argument.
    Int(i64),
    /// Boolean argument.
    Bool(bool),
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Component-level symbol entry.
pub struct ComponentNameEntry {
    /// Component name.
    pub name: String,
    /// Component parameter names.
    pub params: Vec<NameEntry>,
    /// Event handler names.
    pub handlers: Vec<NameEntry>,
    /// CSS scoped class names.
    pub scoped_classes: Vec<NameEntry>,
    /// Local bindings introduced by loops and matches.
    pub local_bindings: Vec<NameEntry>,
}

/// Builds the name graph from HIR.
pub fn build_name_graph(hir: &HirProgram) -> NameGraph {
    NameGraph {
        types: hir.types.iter().map(type_entry).collect(),
        components: hir.components.iter().map(component_entry).collect(),
        imports: Vec::new(),
    }
}

/// Serializes the name graph as compact JSON for compiler artifacts.
pub fn emit_name_graph_json(graph: &NameGraph) -> String {
    let mut json = String::new();
    json.push('{');
    emit_type_entries(&mut json, "types", &graph.types);
    comma(&mut json);
    json.push_str(r#""components":["#);
    for (index, component) in graph.components.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "name", &component.name);
        comma(&mut json);
        emit_name_entries(&mut json, "params", &component.params);
        comma(&mut json);
        emit_name_entries(&mut json, "handlers", &component.handlers);
        comma(&mut json);
        emit_name_entries(&mut json, "scoped_classes", &component.scoped_classes);
        comma(&mut json);
        emit_name_entries(&mut json, "local_bindings", &component.local_bindings);
        json.push('}');
    }
    json.push(']');
    comma(&mut json);
    field_str_array(&mut json, "imports", &graph.imports);
    json.push('}');
    json
}

// Builds a component symbol entry from HIR component data.
fn component_entry(component: &HirComponent) -> ComponentNameEntry {
    let mut local_bindings = BTreeSet::new();
    collect_local_bindings(&component.view, &mut local_bindings);

    ComponentNameEntry {
        name: component.name.clone(),
        params: component
            .params
            .iter()
            .map(|param| NameEntry {
                name: param.name.clone(),
                type_name: Some(param.type_name.clone()),
                span: param.span,
            })
            .collect(),
        handlers: component
            .handlers
            .iter()
            .map(|handler| NameEntry {
                name: handler.event_name.clone(),
                type_name: Some("Handler".to_string()),
                span: handler.span,
            })
            .collect(),
        scoped_classes: component
            .style_scoped
            .as_ref()
            .map(|sheet| {
                sheet
                    .items
                    .iter()
                    .flat_map(|item| match item {
                        crate::ast::StyleItem::Rule(rule) => vec![NameEntry {
                            name: rule.selector.clone(),
                            type_name: Some("CssClass".to_string()),
                            span: rule.span,
                        }],
                        crate::ast::StyleItem::Media(media) => media
                            .rules
                            .iter()
                            .map(|rule| NameEntry {
                                name: rule.selector.clone(),
                                type_name: Some("CssClass".to_string()),
                                span: rule.span,
                            })
                            .collect(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
        local_bindings: local_bindings
            .into_iter()
            .map(|name| NameEntry {
                name,
                type_name: None,
                span: component.span,
            })
            .collect(),
    }
}

// Builds a type symbol entry from a HIR type declaration.
fn type_entry(type_decl: &HirTypeDecl) -> TypeNameEntry {
    TypeNameEntry {
        name: type_decl.name.clone(),
        fields: type_decl
            .fields
            .iter()
            .map(|field| FieldNameEntry {
                name: field.name.clone(),
                type_name: field.type_name.clone(),
                span: field.span,
            })
            .collect(),
        alias: type_decl.alias.as_ref().map(|alias| TypeAliasNameEntry {
            base_type: alias.base_type.clone(),
            checks: alias
                .checks
                .iter()
                .map(|check| TypeCheckNameEntry {
                    name: check.name.clone(),
                    args: check
                        .args
                        .iter()
                        .map(|arg| match arg {
                            crate::hir::HirTypeCheckArg::String(value) => {
                                TypeCheckArgNameEntry::String(value.clone())
                            }
                            crate::hir::HirTypeCheckArg::Int(value) => {
                                TypeCheckArgNameEntry::Int(*value)
                            }
                            crate::hir::HirTypeCheckArg::Bool(value) => {
                                TypeCheckArgNameEntry::Bool(*value)
                            }
                        })
                        .collect(),
                    span: check.span,
                })
                .collect(),
        }),
        span: type_decl.span,
    }
}

// Recursively collects local bindings introduced inside a component view tree.
fn collect_local_bindings(node: &HirViewNode, bindings: &mut BTreeSet<String>) {
    match node {
        HirViewNode::For(for_node) => {
            bindings.insert(for_node.binding.name.clone());
            for child in &for_node.body.children {
                collect_local_bindings(child, bindings);
            }
        }
        HirViewNode::Match(match_node) => {
            for arm in &match_node.arms {
                if let crate::ast::MatchPattern::Some(binding) = &arm.pattern {
                    bindings.insert(binding.name.clone());
                }
                for child in &arm.body.children {
                    collect_local_bindings(child, bindings);
                }
            }
        }
        HirViewNode::Element(element) => {
            for child in &element.children {
                collect_local_bindings(child, bindings);
            }
        }
        HirViewNode::Fragment(fragment) => {
            for child in &fragment.children {
                collect_local_bindings(child, bindings);
            }
        }
        HirViewNode::If(if_node) => {
            for child in &if_node.then_branch.children {
                collect_local_bindings(child, bindings);
            }
            if let Some(else_branch) = &if_node.else_branch {
                for child in &else_branch.children {
                    collect_local_bindings(child, bindings);
                }
            }
        }
        HirViewNode::Text(_) => {}
    }
}

// Appends an array of generic name entries as JSON.
fn emit_name_entries(json: &mut String, name: &str, entries: &[NameEntry]) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":["#);
    for (index, entry) in entries.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "name", &entry.name);
        if let Some(type_name) = &entry.type_name {
            comma(json);
            field_str(json, "type_name", type_name);
        }
        json.push('}');
    }
    json.push(']');
}

// Appends an array of type entries as JSON.
fn emit_type_entries(json: &mut String, name: &str, entries: &[TypeNameEntry]) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":["#);
    for (index, entry) in entries.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "name", &entry.name);
        comma(json);
        match &entry.alias {
            Some(alias) => {
                field_str(json, "shape", "alias");
                comma(json);
                field_str(json, "base_type", &alias.base_type);
                comma(json);
                json.push_str(r#""checks":["#);
                for (check_index, check) in alias.checks.iter().enumerate() {
                    if check_index > 0 {
                        comma(json);
                    }
                    json.push('{');
                    field_str(json, "name", &check.name);
                    comma(json);
                    json.push_str(r#""args":["#);
                    for (arg_index, arg) in check.args.iter().enumerate() {
                        if arg_index > 0 {
                            comma(json);
                        }
                        match arg {
                            TypeCheckArgNameEntry::String(value) => string_value(json, value),
                            TypeCheckArgNameEntry::Int(value) => json.push_str(&value.to_string()),
                            TypeCheckArgNameEntry::Bool(value) => json.push_str(&value.to_string()),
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
        for (field_index, field) in entry.fields.iter().enumerate() {
            if field_index > 0 {
                comma(json);
            }
            json.push('{');
            field_str(json, "name", &field.name);
            comma(json);
            field_str(json, "type_name", &field.type_name);
            json.push('}');
        }
        json.push_str("]}");
    }
    json.push(']');
}

// Appends a JSON array field containing string values.
fn field_str_array(json: &mut String, name: &str, values: &[String]) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":["#);
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        string_value(json, value);
    }
    json.push(']');
}

// Appends a JSON string field name and escaped string value.
fn field_str(json: &mut String, name: &str, value: &str) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    string_value(json, value);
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

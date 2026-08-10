use crate::{check::CheckedProgram, syntax::SourceSpan};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Typed intermediate representation extracted from checker output.
pub struct TypedProgram {
    /// Typed components.
    pub components: Vec<TypedComponent>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Typed component metadata.
pub struct TypedComponent {
    /// Component name.
    pub name: String,
    /// Checked expression types.
    pub expressions: Vec<TypedExpression>,
    /// Typed handler bindings.
    pub handlers: Vec<TypedHandler>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Typed expression metadata.
pub struct TypedExpression {
    /// Expression type display name.
    pub type_name: String,
    /// Expression source span.
    pub span: SourceSpan,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Typed event handler metadata.
pub struct TypedHandler {
    /// Event attribute name.
    pub event_name: String,
    /// Handler payload type.
    pub payload_type: String,
    /// Runtime effect declared for the handler.
    pub effect: String,
    /// State mutated by the handler when present.
    pub state_mutation: Option<String>,
    /// Mutated state type when present.
    pub state_mutation_type: Option<String>,
    /// Assigned state value expression when present.
    pub state_mutation_value: Option<String>,
    /// Handler source span.
    pub span: SourceSpan,
}

/// Lowers checker output into typed IR.
pub fn lower_checked_program_to_typed_ir(checked: &CheckedProgram) -> TypedProgram {
    TypedProgram {
        components: checked
            .components
            .iter()
            .map(|component| TypedComponent {
                name: component.name.clone(),
                expressions: component
                    .checked_exprs
                    .iter()
                    .map(|expr| TypedExpression {
                        type_name: expr.type_name.clone(),
                        span: expr.span,
                    })
                    .collect(),
                handlers: component
                    .handlers
                    .iter()
                    .map(|handler| TypedHandler {
                        event_name: handler.event_name.clone(),
                        payload_type: handler.payload_type.clone(),
                        effect: handler.effect.clone(),
                        state_mutation: handler.state_mutation.clone(),
                        state_mutation_type: handler.state_mutation_type.clone(),
                        state_mutation_value: handler.state_mutation_value.clone(),
                        span: handler.span,
                    })
                    .collect(),
            })
            .collect(),
    }
}

/// Emits typed IR as compact JSON for inspection.
pub fn emit_typed_ir_json(program: &TypedProgram) -> String {
    let mut json = String::new();
    json.push('{');
    json.push_str(r#""components":["#);
    for (index, component) in program.components.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "name", &component.name);
        comma(&mut json);
        field_u32(
            &mut json,
            "expression_count",
            component.expressions.len() as u32,
        );
        comma(&mut json);
        json.push_str(r#""handlers":["#);
        for (handler_index, handler) in component.handlers.iter().enumerate() {
            if handler_index > 0 {
                comma(&mut json);
            }
            json.push('{');
            field_str(&mut json, "event_name", &handler.event_name);
            comma(&mut json);
            field_str(&mut json, "payload_type", &handler.payload_type);
            comma(&mut json);
            field_str(&mut json, "effect", &handler.effect);
            if let Some(state_mutation) = &handler.state_mutation {
                comma(&mut json);
                field_str(&mut json, "state_mutation", state_mutation);
            }
            if let Some(state_mutation_type) = &handler.state_mutation_type {
                comma(&mut json);
                field_str(&mut json, "state_mutation_type", state_mutation_type);
            }
            if let Some(state_mutation_value) = &handler.state_mutation_value {
                comma(&mut json);
                field_str(&mut json, "state_mutation_value", state_mutation_value);
            }
            json.push('}');
        }
        json.push_str("]}");
    }
    json.push_str("]}");
    json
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

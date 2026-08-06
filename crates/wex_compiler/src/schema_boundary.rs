use crate::name_graph::{NameGraph, TypeCheckArgNameEntry};

/// Schema boundary artifact version.
pub const SCHEMA_BOUNDARY_VERSION: &str = "wex.schema-boundary.v1";

#[derive(Debug, Clone, PartialEq, Eq)]
/// Runtime schema boundary plan owned by Rust/Wasm validation.
pub struct SchemaBoundaryPlan {
    /// Schemas included in the boundary.
    pub schemas: Vec<SchemaBoundarySchema>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// One schema entry with a stable numeric id.
pub struct SchemaBoundarySchema {
    /// Stable schema id.
    pub id: u32,
    /// Schema name.
    pub name: String,
    /// Schema shape.
    pub kind: SchemaBoundarySchemaKind,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Schema boundary shape.
pub enum SchemaBoundarySchemaKind {
    /// Strict object schema with fields.
    Object {
        /// Whether extra fields are rejected.
        strict: bool,
        /// Object fields.
        fields: Vec<SchemaBoundaryField>,
    },
    /// Scalar alias schema with runtime checks.
    Alias {
        /// Base scalar type.
        base_type: String,
        /// Checks applied to the alias.
        checks: Vec<SchemaBoundaryCheck>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Field inside an object schema boundary.
pub struct SchemaBoundaryField {
    /// Field name.
    pub name: String,
    /// Field type display name.
    pub type_name: String,
    /// Whether the field is required.
    pub required: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Scalar validation check inside a schema boundary.
pub struct SchemaBoundaryCheck {
    /// Stable check id.
    pub id: u32,
    /// Check name.
    pub name: String,
    /// Literal check arguments.
    pub args: Vec<TypeCheckArgNameEntry>,
}

/// Builds the schema boundary plan from the name graph.
pub fn plan_schema_boundary(graph: &NameGraph) -> SchemaBoundaryPlan {
    let mut next_check_id = 0;
    let schemas = graph
        .types
        .iter()
        .enumerate()
        .map(|(schema_index, schema)| {
            let kind = match &schema.alias {
                Some(alias) => SchemaBoundarySchemaKind::Alias {
                    base_type: alias.base_type.clone(),
                    checks: alias
                        .checks
                        .iter()
                        .map(|check| {
                            let id = next_check_id;
                            next_check_id += 1;
                            SchemaBoundaryCheck {
                                id,
                                name: check.name.clone(),
                                args: check.args.clone(),
                            }
                        })
                        .collect(),
                },
                None => SchemaBoundarySchemaKind::Object {
                    strict: true,
                    fields: schema
                        .fields
                        .iter()
                        .map(|field| SchemaBoundaryField {
                            name: field.name.clone(),
                            type_name: field.type_name.clone(),
                            required: !field.type_name.starts_with("Option<"),
                        })
                        .collect(),
                },
            };

            SchemaBoundarySchema {
                id: schema_index as u32,
                name: schema.name.clone(),
                kind,
            }
        })
        .collect();

    SchemaBoundaryPlan { schemas }
}

/// Emits the schema boundary plan as JSON.
pub fn emit_schema_boundary_plan_json(plan: &SchemaBoundaryPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "schema_version", SCHEMA_BOUNDARY_VERSION);
    comma(&mut json);
    field_str(&mut json, "runtime_owner", "rust_wasm");
    comma(&mut json);
    field_bool(&mut json, "compile_time_fixture_validation", true);
    comma(&mut json);
    field_bool(&mut json, "js_validation_core", false);
    comma(&mut json);
    field_bool(&mut json, "wasm_required_by_default", false);
    comma(&mut json);
    field_str(&mut json, "activation", "explicit_runtime_boundary_only");
    comma(&mut json);
    json.push_str(r#""diagnostic_contract":["#);
    string_value(&mut json, "stable_schema_ids");
    comma(&mut json);
    string_value(&mut json, "stable_check_ids");
    comma(&mut json);
    string_value(&mut json, "schema_paths");
    comma(&mut json);
    string_value(&mut json, "structured_issues");
    json.push(']');
    comma(&mut json);
    json.push_str(r#""schemas":["#);

    for (index, schema) in plan.schemas.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        emit_schema(&mut json, schema);
    }

    json.push(']');
    json.push('}');
    json
}

// Appends one schema boundary entry as JSON.
fn emit_schema(json: &mut String, schema: &SchemaBoundarySchema) {
    json.push('{');
    json.push_str(r#""id":"#);
    json.push_str(&schema.id.to_string());
    comma(json);
    field_str(json, "name", &schema.name);
    comma(json);

    match &schema.kind {
        SchemaBoundarySchemaKind::Object { strict, fields } => {
            field_str(json, "kind", "object");
            comma(json);
            field_str(json, "runtime_owner", "rust_wasm");
            comma(json);
            field_bool(json, "strict", *strict);
            comma(json);
            json.push_str(r#""fields":["#);
            for (index, field) in fields.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                field_str(json, "name", &field.name);
                comma(json);
                field_str(json, "type_name", &field.type_name);
                comma(json);
                field_bool(json, "required", field.required);
                json.push('}');
            }
            json.push(']');
        }
        SchemaBoundarySchemaKind::Alias { base_type, checks } => {
            field_str(json, "kind", "alias");
            comma(json);
            field_str(json, "runtime_owner", "rust_wasm");
            comma(json);
            field_str(json, "base_type", base_type);
            comma(json);
            json.push_str(r#""checks":["#);
            for (index, check) in checks.iter().enumerate() {
                if index > 0 {
                    comma(json);
                }
                json.push('{');
                json.push_str(r#""id":"#);
                json.push_str(&check.id.to_string());
                comma(json);
                field_str(json, "name", &check.name);
                comma(json);
                field_str(json, "runtime_owner", "rust_wasm");
                comma(json);
                json.push_str(r#""args":["#);
                for (arg_index, arg) in check.args.iter().enumerate() {
                    if arg_index > 0 {
                        comma(json);
                    }
                    emit_check_arg(json, arg);
                }
                json.push_str("]}");
            }
            json.push(']');
        }
    }
    json.push('}');
}

// Appends one scalar check argument as JSON.
fn emit_check_arg(json: &mut String, arg: &TypeCheckArgNameEntry) {
    json.push('{');
    match arg {
        TypeCheckArgNameEntry::String(value) => {
            field_str(json, "kind", "string");
            comma(json);
            field_str(json, "value", value);
        }
        TypeCheckArgNameEntry::Int(value) => {
            field_str(json, "kind", "int");
            comma(json);
            json.push_str(r#""value":"#);
            json.push_str(&value.to_string());
        }
        TypeCheckArgNameEntry::Bool(value) => {
            field_str(json, "kind", "bool");
            comma(json);
            json.push_str(r#""value":"#);
            json.push_str(&value.to_string());
        }
    }
    json.push('}');
}

// Appends a JSON boolean field name and value.
fn field_bool(json: &mut String, name: &str, value: bool) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(if value { "true" } else { "false" });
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

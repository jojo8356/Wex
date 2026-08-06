use crate::{
    name_graph::{NameGraph, TypeCheckArgNameEntry},
    syntax::SourceSpan,
};

/// Schema graph artifact version.
pub const SCHEMA_GRAPH_VERSION: &str = "wex.schemas.v1";

/// Emits the type schema graph as JSON for inspection and schema boundaries.
pub fn emit_schema_graph_json(graph: &NameGraph, source_name: &str) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "schema_version", SCHEMA_GRAPH_VERSION);
    comma(&mut json);
    field_str(&mut json, "source", source_name);
    comma(&mut json);
    json.push_str(r#""schemas":["#);

    for (index, schema) in graph.types.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "name", &schema.name);
        comma(&mut json);
        emit_span(&mut json, "span", schema.span);
        comma(&mut json);

        match &schema.alias {
            Some(alias) => {
                field_str(&mut json, "kind", "alias");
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
                    emit_span(&mut json, "span", check.span);
                    comma(&mut json);
                    json.push_str(r#""args":["#);
                    for (arg_index, arg) in check.args.iter().enumerate() {
                        if arg_index > 0 {
                            comma(&mut json);
                        }
                        emit_check_arg(&mut json, arg);
                    }
                    json.push_str("]}");
                }
                json.push(']');
            }
            None => {
                field_str(&mut json, "kind", "object");
                comma(&mut json);
                field_bool(&mut json, "strict", true);
                comma(&mut json);
                json.push_str(r#""fields":["#);
                for (field_index, field) in schema.fields.iter().enumerate() {
                    if field_index > 0 {
                        comma(&mut json);
                    }
                    json.push('{');
                    field_str(&mut json, "name", &field.name);
                    comma(&mut json);
                    field_str(&mut json, "type_name", &field.type_name);
                    comma(&mut json);
                    field_bool(
                        &mut json,
                        "required",
                        !field.type_name.starts_with("Option<"),
                    );
                    comma(&mut json);
                    emit_span(&mut json, "span", field.span);
                    json.push('}');
                }
                json.push(']');
            }
        }
        json.push('}');
    }

    json.push(']');
    json.push('}');
    json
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

// Appends a source span object as JSON.
fn emit_span(json: &mut String, name: &str, span: SourceSpan) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":{"start":"#);
    json.push_str(&span.start.to_string());
    json.push_str(r#","end":"#);
    json.push_str(&span.end.to_string());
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

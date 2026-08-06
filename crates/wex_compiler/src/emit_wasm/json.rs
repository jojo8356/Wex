//! JSON artifact emission for Wasm plans.

use super::*;

/// Serializes the Wasm plan metadata as compact JSON.
pub fn emit_wasm_plan_json(plan: &WasmPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "component_name", &plan.component_name);
    comma(&mut json);
    field_str(&mut json, "crate_name", &plan.crate_name);
    comma(&mut json);
    field_u32(&mut json, "cargo_toml_bytes", plan.cargo_toml.len() as u32);
    comma(&mut json);
    field_u32(&mut json, "lib_rs_bytes", plan.lib_rs.len() as u32);
    comma(&mut json);
    json.push_str(r#""handlers":["#);
    for (index, handler) in plan.handlers.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "event_name", &handler.event_name);
        comma(&mut json);
        field_str(&mut json, "entrypoint", &handler.entrypoint);
        comma(&mut json);
        field_str(&mut json, "payload_type", &handler.payload_type);
        comma(&mut json);
        field_str(&mut json, "effect", &handler.effect);
        comma(&mut json);
        field_u32(&mut json, "render_node_id", handler.render_node_id);
        if let Some(state_mutation) = &handler.state_mutation {
            comma(&mut json);
            field_str(&mut json, "state_mutation", state_mutation);
        }
        json.push('}');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""keyed_lists":["#);
    for (index, list) in plan.keyed_lists.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_u32(&mut json, "render_node_id", list.render_node_id);
        comma(&mut json);
        field_str(&mut json, "key_type", &list.key_type);
        comma(&mut json);
        field_str(&mut json, "iterable", &list.iterable);
        comma(&mut json);
        field_str(&mut json, "iterable_type", &list.iterable_type);
        comma(&mut json);
        field_str(&mut json, "state_source", &list.state_source);
        comma(&mut json);
        field_str(&mut json, "state_type", &list.state_type);
        comma(&mut json);
        field_str(&mut json, "item_binding", &list.item_binding);
        comma(&mut json);
        field_str(&mut json, "item_type", &list.item_type);
        comma(&mut json);
        field_str(&mut json, "key_expr", &list.key_expr);
        comma(&mut json);
        field_str(&mut json, "template_html", &list.template_html);
        comma(&mut json);
        field_str(&mut json, "snapshot_key", &list.snapshot_key);
        comma(&mut json);
        field_str(&mut json, "snapshot_html", &list.snapshot_html);
        comma(&mut json);
        json.push_str(r#""snapshot_rows":["#);
        for (row_index, row) in list.snapshot_rows.iter().enumerate() {
            if row_index > 0 {
                comma(&mut json);
            }
            json.push('{');
            field_str(&mut json, "key", &row.key);
            comma(&mut json);
            field_str(&mut json, "html", &row.html);
            json.push('}');
        }
        json.push(']');
        comma(&mut json);
        field_str(&mut json, "diff_entrypoint", &list.diff_entrypoint);
        comma(&mut json);
        field_str(
            &mut json,
            "transport_entrypoint",
            &list.transport_entrypoint,
        );
        comma(&mut json);
        field_str_array(
            &mut json,
            "handler_state_entrypoints",
            &list.handler_state_entrypoints,
        );
        comma(&mut json);
        field_str_array(
            &mut json,
            "host_dispatch_entrypoints",
            &list.host_dispatch_entrypoints,
        );
        comma(&mut json);
        field_str_array(
            &mut json,
            "descriptor_entrypoints",
            &list.descriptor_entrypoints,
        );
        comma(&mut json);
        field_str_array(
            &mut json,
            "no_arg_descriptor_entrypoints",
            &list.no_arg_descriptor_entrypoints,
        );
        json.push('}');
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

use crate::emit_wasm::WasmPlan;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Wasm loading policy emitted for runtime-capable components.
pub struct WasmLoadingManifest {
    /// Component name.
    pub component_name: String,
    /// Wasm artifact path.
    pub wasm: String,
    /// Loading strategy.
    pub loading: String,
    /// Wasm instantiation API strategy.
    pub instantiate: String,
    /// Required MIME type.
    pub mime: String,
    /// Whether Wasm should be preloaded.
    pub preload: bool,
    /// Fallback instantiation strategy.
    pub fallback: String,
    /// Whether Wasm blocks first render.
    pub blocks_first_render: bool,
    /// Events that trigger lazy loading.
    pub trigger_events: Vec<String>,
    /// Readiness contract before handler dispatch.
    pub readiness_contract: String,
}

/// Builds a lazy Wasm loading manifest for an interactive Wasm plan.
pub fn plan_wasm_loading_manifest(plan: &WasmPlan) -> WasmLoadingManifest {
    WasmLoadingManifest {
        component_name: plan.component_name.clone(),
        wasm: format!("{}.wasm", plan.component_name),
        loading: "defer_until_interactive".to_string(),
        instantiate: "instantiateStreaming".to_string(),
        mime: "application/wasm".to_string(),
        preload: false,
        fallback: "array_buffer_instantiate".to_string(),
        blocks_first_render: false,
        trigger_events: vec![
            "pointerdown".to_string(),
            "focusin".to_string(),
            "click".to_string(),
            "input".to_string(),
            "change".to_string(),
            "submit".to_string(),
        ],
        readiness_contract: "wasm_ready_before_handler_dispatch".to_string(),
    }
}

/// Builds a no-Wasm loading manifest for static components.
pub fn plan_static_wasm_loading_manifest(component_name: &str) -> WasmLoadingManifest {
    WasmLoadingManifest {
        component_name: component_name.to_string(),
        wasm: String::new(),
        loading: "not_required_static".to_string(),
        instantiate: "not_required".to_string(),
        mime: String::new(),
        preload: false,
        fallback: "not_required".to_string(),
        blocks_first_render: false,
        trigger_events: Vec::new(),
        readiness_contract: "not_required".to_string(),
    }
}

/// Emits a Wasm loading manifest as compact JSON.
pub fn emit_wasm_loading_manifest_json(manifest: &WasmLoadingManifest) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "component_name", &manifest.component_name);
    comma(&mut json);
    field_str(&mut json, "wasm", &manifest.wasm);
    comma(&mut json);
    field_str(&mut json, "loading", &manifest.loading);
    comma(&mut json);
    field_str(&mut json, "instantiate", &manifest.instantiate);
    comma(&mut json);
    field_str(&mut json, "mime", &manifest.mime);
    comma(&mut json);
    field_bool(&mut json, "preload", manifest.preload);
    comma(&mut json);
    field_str(&mut json, "fallback", &manifest.fallback);
    comma(&mut json);
    field_bool(
        &mut json,
        "blocks_first_render",
        manifest.blocks_first_render,
    );
    comma(&mut json);
    field_str_array(&mut json, "trigger_events", &manifest.trigger_events);
    comma(&mut json);
    field_str(
        &mut json,
        "readiness_contract",
        &manifest.readiness_contract,
    );
    json.push('}');
    json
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

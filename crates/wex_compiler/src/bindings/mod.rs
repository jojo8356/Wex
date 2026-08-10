use crate::{
    emit_wasm::WasmPlan,
    ir::{CheckedAttributeValue, RenderComponent, RenderNode},
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Complete browser binding plan for one render component.
pub struct BindingPlan {
    pub component_name: String,
    pub bindings: Vec<WebApiBindingNeed>,
    pub dom_handles: Vec<DomHandleNeed>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Required Web API binding between a render node and generated Wasm.
pub struct WebApiBindingNeed {
    pub name: String,
    pub browser_surface: String,
    pub render_node_id: crate::ir::NodeId,
    pub wasm_entrypoint: String,
    pub ownership: String,
    pub cleanup_required: bool,
    pub approved_by_architecture: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Opaque DOM handle required by runtime-owned browser operations.
pub struct DomHandleNeed {
    pub handle_id: String,
    pub render_node_id: crate::ir::NodeId,
    pub browser_surface: String,
    pub owner: String,
    pub lifetime: String,
    pub opaque: bool,
    pub exported: bool,
    pub cleanup_binding: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Binding planning error with a user-facing message.
pub struct BindingPlanError {
    pub message: String,
}

/// Constructors for binding planning errors.
impl BindingPlanError {
    // Creates a binding error while accepting owned or borrowed text.
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Plans the browser-side bindings needed by an interactive render component.
pub fn plan_bindings(
    component: &RenderComponent,
    wasm: &WasmPlan,
) -> Result<BindingPlan, BindingPlanError> {
    let interactive_nodes = collect_event_handler_nodes(&component.root);
    let mut bindings = Vec::new();

    if !interactive_nodes.is_empty() {
        bindings.push(binding_need(
            "dom.handle",
            "Element",
            component.root.node_id,
            &format!("{}_mount", component.name),
            false,
        ));
        bindings.push(binding_need(
            "component.unmount",
            "Lifecycle",
            component.root.node_id,
            &format!("{}_unmount", component.name),
            true,
        ));
        bindings.push(binding_need(
            "dom.apply_patch_batch",
            "Element",
            component.root.node_id,
            &format!("{}_apply_patch_batch", component.name),
            false,
        ));
    }

    for (index, node) in interactive_nodes.iter().enumerate() {
        let Some(handler) = wasm.handlers.get(index) else {
            return Err(BindingPlanError::new(format!(
                "Missing Wasm handler for interactive node n{}.",
                node.node_id.0
            )));
        };

        bindings.push(binding_need(
            event_binding_name(&handler.event_name),
            "Event",
            node.node_id,
            &handler.entrypoint,
            false,
        ));
        bindings.push(binding_need(
            "listener.attach",
            "EventTarget",
            node.node_id,
            &handler.entrypoint,
            false,
        ));
        bindings.push(binding_need(
            "listener.detach",
            "EventTarget",
            node.node_id,
            &handler.entrypoint,
            true,
        ));
    }

    validate_binding_allowlist(&bindings)?;

    Ok(BindingPlan {
        component_name: component.name.clone(),
        bindings,
        dom_handles: plan_dom_handles(component, &interactive_nodes),
    })
}

/// Rejects generated bindings that are outside the architecture allowlist.
pub fn validate_binding_allowlist(bindings: &[WebApiBindingNeed]) -> Result<(), BindingPlanError> {
    for binding in bindings {
        if !is_allowlisted(&binding.name) {
            return Err(BindingPlanError::new(format!(
                "Binding `{}` is not allowlisted.",
                binding.name
            )));
        }
    }
    Ok(())
}

/// Emits binding plans as stable JSON for inspect and policy verification.
pub fn emit_bindings_json(plan: &BindingPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "component_name", &plan.component_name);
    comma(&mut json);
    json.push_str(r#""bindings":["#);
    for (index, binding) in plan.bindings.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "name", &binding.name);
        comma(&mut json);
        field_str(&mut json, "browser_surface", &binding.browser_surface);
        comma(&mut json);
        field_u32(&mut json, "render_node_id", binding.render_node_id.0);
        comma(&mut json);
        field_str(&mut json, "wasm_entrypoint", &binding.wasm_entrypoint);
        comma(&mut json);
        field_str(&mut json, "ownership", &binding.ownership);
        comma(&mut json);
        field_bool(&mut json, "cleanup_required", binding.cleanup_required);
        comma(&mut json);
        field_bool(
            &mut json,
            "approved_by_architecture",
            binding.approved_by_architecture,
        );
        json.push('}');
    }
    json.push_str("],");
    json.push_str(r#""dom_handles":["#);
    for (index, handle) in plan.dom_handles.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "handle_id", &handle.handle_id);
        comma(&mut json);
        field_u32(&mut json, "render_node_id", handle.render_node_id.0);
        comma(&mut json);
        field_str(&mut json, "browser_surface", &handle.browser_surface);
        comma(&mut json);
        field_str(&mut json, "owner", &handle.owner);
        comma(&mut json);
        field_str(&mut json, "lifetime", &handle.lifetime);
        comma(&mut json);
        field_bool(&mut json, "opaque", handle.opaque);
        comma(&mut json);
        field_bool(&mut json, "exported", handle.exported);
        comma(&mut json);
        field_str(&mut json, "cleanup_binding", &handle.cleanup_binding);
        json.push('}');
    }
    json.push_str("]}");
    json
}

// Creates component-owned opaque DOM handles for interactive components.
fn plan_dom_handles(
    component: &RenderComponent,
    interactive_nodes: &[&RenderNode],
) -> Vec<DomHandleNeed> {
    if interactive_nodes.is_empty() {
        return Vec::new();
    }

    vec![DomHandleNeed {
        handle_id: format!("{}_root_handle", component.name),
        render_node_id: component.root.node_id,
        browser_surface: "Element".to_string(),
        owner: "ComponentInstance".to_string(),
        lifetime: "component".to_string(),
        opaque: true,
        exported: false,
        cleanup_binding: "component.unmount".to_string(),
    }]
}

// Collects render nodes that require event listener bindings.
fn collect_event_handler_nodes(node: &RenderNode) -> Vec<&RenderNode> {
    let mut nodes = Vec::new();
    if node.attrs.iter().any(|attr| {
        is_event_handler_attribute(&attr.name)
            && matches!(attr.value, CheckedAttributeValue::EventHandler)
    }) {
        nodes.push(node);
    }

    for child in &node.children {
        nodes.extend(collect_event_handler_nodes(child));
    }

    nodes
}

// Identifies DOM event attributes that require listener bindings.
fn is_event_handler_attribute(name: &str) -> bool {
    matches!(name, "onClick" | "onInput" | "onChange" | "onSubmit")
}

// Converts Wex event handler names into explicit binding capability names.
fn event_binding_name(event_name: &str) -> &'static str {
    match event_name {
        "onInput" => "input.event",
        "onChange" => "change.event",
        "onSubmit" => "submit.event",
        _ => "click.event",
    }
}

// Builds a binding record with the standard component ownership policy.
fn binding_need(
    name: &str,
    browser_surface: &str,
    render_node_id: crate::ir::NodeId,
    wasm_entrypoint: &str,
    cleanup_required: bool,
) -> WebApiBindingNeed {
    WebApiBindingNeed {
        name: name.to_string(),
        browser_surface: browser_surface.to_string(),
        render_node_id,
        wasm_entrypoint: wasm_entrypoint.to_string(),
        ownership: "ComponentInstance".to_string(),
        cleanup_required,
        approved_by_architecture: true,
    }
}

// Keeps the browser boundary restricted to explicitly reviewed operations.
fn is_allowlisted(name: &str) -> bool {
    matches!(
        name,
        "click.event"
            | "input.event"
            | "change.event"
            | "submit.event"
            | "listener.attach"
            | "listener.detach"
            | "dom.handle"
            | "component.unmount"
            | "dom.apply_patch_batch"
            | "dom.apply_keyed_list_patch"
    )
}

// Emits a JSON string field for binding inspect output.
fn field_str(json: &mut String, name: &str, value: &str) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    string_value(json, value);
}

// Emits a JSON boolean field for policy evidence.
fn field_bool(json: &mut String, name: &str, value: bool) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(if value { "true" } else { "false" });
}

// Emits a JSON u32 field for render node ids.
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

// Keeps comma placement explicit in hand-written JSON output.
fn comma(json: &mut String) {
    json.push(',');
}

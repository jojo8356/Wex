use crate::{bindings::BindingPlan, patch_plan::PatchPlan, wasm_loading::WasmLoadingManifest};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Runtime adapter contract between Wasm exports and browser host bindings.
pub struct RuntimeAdapterPlan {
    /// Component name.
    pub component_name: String,
    /// Runtime strategy name.
    pub strategy: String,
    /// Whether core JavaScript is required.
    pub core_js_required: bool,
    /// Wasm loading mode.
    pub wasm_loading: String,
    /// Events that trigger lazy Wasm readiness.
    pub trigger_events: Vec<String>,
    /// Contract enforced before dispatching to Wasm.
    pub readiness_contract: String,
    /// Ordered runtime phases.
    pub phases: Vec<String>,
    /// DOM handle policies.
    pub dom_handle_policies: Vec<RuntimeDomHandlePolicy>,
    /// Listener bindings.
    pub listener_bindings: Vec<RuntimeListenerBinding>,
    /// Dispatch bindings.
    pub dispatch_bindings: Vec<RuntimeDispatchBinding>,
    /// Keyed-list patch bindings.
    pub keyed_list_patches: Vec<RuntimeKeyedListPatch>,
    /// Cleanup bindings.
    pub cleanup_bindings: Vec<RuntimeCleanupBinding>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Opaque DOM handle policy required by the runtime host.
pub struct RuntimeDomHandlePolicy {
    /// Opaque handle id.
    pub handle_id: String,
    /// Render node id referenced by the handle.
    pub render_node_id: crate::ir::NodeId,
    /// Browser surface that owns the handle.
    pub browser_surface: String,
    /// Handle owner.
    pub owner: String,
    /// Handle lifetime policy.
    pub lifetime: String,
    /// Whether the handle is opaque.
    pub opaque: bool,
    /// Whether the handle escapes runtime exports.
    pub exported: bool,
    /// Cleanup binding required for the handle.
    pub cleanup_binding: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Runtime listener binding from a DOM event to a Wasm entrypoint.
pub struct RuntimeListenerBinding {
    /// Render node id that owns the listener.
    pub render_node_id: crate::ir::NodeId,
    /// DOM event name.
    pub event: String,
    /// Events that can trigger Wasm loading.
    pub trigger_events: Vec<String>,
    /// Readiness contract before dispatch.
    pub readiness_contract: String,
    /// Wasm entrypoint invoked by the listener.
    pub wasm_entrypoint: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Runtime dispatch binding for event and row-input dispatch.
pub struct RuntimeDispatchBinding {
    /// Render node id associated with the dispatch.
    pub render_node_id: crate::ir::NodeId,
    /// DOM event name.
    pub event: String,
    /// Wasm entrypoint invoked by dispatch.
    pub wasm_entrypoint: String,
    /// Host binding used to apply patches.
    pub patch_host_binding: String,
    /// Optional row input payload.
    pub payload: Option<String>,
    /// Optional runtime-state replacement entrypoint.
    pub runtime_state_replace_entrypoint: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Runtime keyed-list patch contract.
pub struct RuntimeKeyedListPatch {
    /// Repeated render node id.
    pub render_node_id: crate::ir::NodeId,
    /// Key type used for reconciliation.
    pub key_type: String,
    /// Host binding used to apply keyed-list patches.
    pub patch_host_binding: String,
    /// Diff strategy name.
    pub diff_strategy: String,
    /// Row input source expression.
    pub row_input_source: String,
    /// Row input type.
    pub row_input_type: String,
    /// Supported compact diff operations.
    pub diff_ops: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Cleanup binding executed when the runtime unmounts a component.
pub struct RuntimeCleanupBinding {
    /// Render node id associated with cleanup.
    pub render_node_id: crate::ir::NodeId,
    /// Binding name to execute.
    pub binding: String,
}

/// Builds the runtime adapter plan from bindings, patches, and Wasm loading policy.
pub fn plan_runtime_adapter(
    bindings: &BindingPlan,
    patch: &PatchPlan,
    wasm_loading: &WasmLoadingManifest,
) -> RuntimeAdapterPlan {
    let listener_bindings = bindings
        .bindings
        .iter()
        .filter(|binding| binding.name == "listener.attach")
        .map(|binding| RuntimeListenerBinding {
            render_node_id: binding.render_node_id,
            event: event_from_binding(&binding.wasm_entrypoint),
            trigger_events: wasm_loading.trigger_events.clone(),
            readiness_contract: wasm_loading.readiness_contract.clone(),
            wasm_entrypoint: binding.wasm_entrypoint.clone(),
        })
        .collect::<Vec<_>>();

    let dispatch_bindings = patch
        .ops
        .iter()
        .map(|op| RuntimeDispatchBinding {
            render_node_id: op.render_node_id,
            event: dom_event_from_trigger(&op.trigger),
            wasm_entrypoint: bindings
                .bindings
                .iter()
                .find(|binding| {
                    is_event_binding(&binding.name) && binding.render_node_id == op.render_node_id
                })
                .map(|binding| binding.wasm_entrypoint.clone())
                .unwrap_or_default(),
            patch_host_binding: op.host_binding.clone(),
            payload: None,
            runtime_state_replace_entrypoint: None,
        })
        .chain(row_input_dispatch_bindings(bindings, patch))
        .collect::<Vec<_>>();

    let cleanup_bindings = bindings
        .bindings
        .iter()
        .filter(|binding| binding.cleanup_required)
        .map(|binding| RuntimeCleanupBinding {
            render_node_id: binding.render_node_id,
            binding: binding.name.clone(),
        })
        .collect::<Vec<_>>();
    let keyed_list_patches = patch
        .keyed_lists
        .iter()
        .map(|list| RuntimeKeyedListPatch {
            render_node_id: list.target_node_id,
            key_type: list.key_type.clone(),
            patch_host_binding: list.host_binding.clone(),
            diff_strategy: list.diff_strategy.clone(),
            row_input_source: list.row_input_source.clone(),
            row_input_type: list.row_input_type.clone(),
            diff_ops: list.diff_ops.iter().map(|op| op.op.clone()).collect(),
        })
        .collect::<Vec<_>>();

    RuntimeAdapterPlan {
        component_name: bindings.component_name.clone(),
        strategy: "rust_wasm_host_adapter".to_string(),
        core_js_required: false,
        wasm_loading: wasm_loading.loading.clone(),
        trigger_events: wasm_loading.trigger_events.clone(),
        readiness_contract: wasm_loading.readiness_contract.clone(),
        phases: vec![
            "attach_listeners".to_string(),
            "ensure_wasm_ready".to_string(),
            "dispatch_handler".to_string(),
            "apply_patch_batch".to_string(),
            "cleanup_listeners".to_string(),
        ],
        dom_handle_policies: bindings
            .dom_handles
            .iter()
            .map(|handle| RuntimeDomHandlePolicy {
                handle_id: handle.handle_id.clone(),
                render_node_id: handle.render_node_id,
                browser_surface: handle.browser_surface.clone(),
                owner: handle.owner.clone(),
                lifetime: handle.lifetime.clone(),
                opaque: handle.opaque,
                exported: handle.exported,
                cleanup_binding: handle.cleanup_binding.clone(),
            })
            .collect(),
        listener_bindings,
        dispatch_bindings,
        keyed_list_patches,
        cleanup_bindings,
    }
}

/// Serializes the verbose runtime adapter plan as JSON.
pub fn emit_runtime_adapter_json(plan: &RuntimeAdapterPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "schema_version", "wex.runtime-adapter.v1");
    comma(&mut json);
    field_str(&mut json, "component_name", &plan.component_name);
    comma(&mut json);
    field_str(&mut json, "strategy", &plan.strategy);
    comma(&mut json);
    field_bool(&mut json, "core_js_required", plan.core_js_required);
    comma(&mut json);
    field_str(&mut json, "wasm_loading", &plan.wasm_loading);
    comma(&mut json);
    field_str_array(&mut json, "trigger_events", &plan.trigger_events);
    comma(&mut json);
    field_str(&mut json, "readiness_contract", &plan.readiness_contract);
    comma(&mut json);
    field_str_array(&mut json, "phases", &plan.phases);
    comma(&mut json);
    emit_dom_handle_policies(&mut json, &plan.dom_handle_policies);
    comma(&mut json);
    emit_listener_bindings(&mut json, &plan.listener_bindings);
    comma(&mut json);
    emit_dispatch_bindings(&mut json, &plan.dispatch_bindings);
    comma(&mut json);
    emit_keyed_list_patches(&mut json, &plan.keyed_list_patches);
    comma(&mut json);
    emit_cleanup_bindings(&mut json, &plan.cleanup_bindings);
    json.push('}');
    json
}

/// Serializes the runtime adapter plan in compact host-facing JSON.
pub fn emit_runtime_adapter_compact_json(plan: &RuntimeAdapterPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_u32(&mut json, "v", 1);
    comma(&mut json);
    field_str(&mut json, "c", &plan.component_name);
    comma(&mut json);
    field_bool(&mut json, "j", plan.core_js_required);
    comma(&mut json);
    field_str(&mut json, "w", &plan.wasm_loading);
    comma(&mut json);
    field_str_array(&mut json, "t", &plan.trigger_events);
    comma(&mut json);
    field_str(&mut json, "r", &plan.readiness_contract);
    comma(&mut json);
    json.push_str(r#""h":["#);
    for (index, handle) in plan.dom_handle_policies.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('[');
        string_value(&mut json, &handle.handle_id);
        comma(&mut json);
        json.push_str(&handle.render_node_id.0.to_string());
        json.push(']');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""l":["#);
    for (index, listener) in plan.listener_bindings.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('[');
        json.push_str(&listener.render_node_id.0.to_string());
        comma(&mut json);
        string_value(&mut json, &listener.event);
        comma(&mut json);
        string_value(&mut json, &listener.wasm_entrypoint);
        json.push(']');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""d":["#);
    for (index, dispatch) in plan.dispatch_bindings.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('[');
        json.push_str(&dispatch.render_node_id.0.to_string());
        comma(&mut json);
        string_value(&mut json, &dispatch.event);
        comma(&mut json);
        string_value(&mut json, &dispatch.wasm_entrypoint);
        comma(&mut json);
        string_value(&mut json, &dispatch.patch_host_binding);
        if let Some(payload) = &dispatch.payload {
            comma(&mut json);
            string_value(&mut json, payload);
            if let Some(replace_entrypoint) = &dispatch.runtime_state_replace_entrypoint {
                comma(&mut json);
                string_value(&mut json, replace_entrypoint);
            }
        }
        json.push(']');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""k":["#);
    for (index, list) in plan.keyed_list_patches.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('[');
        json.push_str(&list.render_node_id.0.to_string());
        comma(&mut json);
        string_value(&mut json, &list.key_type);
        comma(&mut json);
        string_value(&mut json, &list.patch_host_binding);
        comma(&mut json);
        string_value(&mut json, &list.diff_strategy);
        comma(&mut json);
        json.push('[');
        for (op_index, op) in list.diff_ops.iter().enumerate() {
            if op_index > 0 {
                comma(&mut json);
            }
            string_value(&mut json, compact_keyed_list_op(op));
        }
        json.push(']');
        json.push(']');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""x":["#);
    for (index, cleanup) in plan.cleanup_bindings.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('[');
        json.push_str(&cleanup.render_node_id.0.to_string());
        comma(&mut json);
        string_value(&mut json, &cleanup.binding);
        json.push(']');
    }
    json.push_str("]}");
    json
}

// Infers the DOM event name from a generated Wasm entrypoint.
fn event_from_binding(wasm_entrypoint: &str) -> String {
    if wasm_entrypoint.contains("_onClick_") {
        "click".to_string()
    } else if wasm_entrypoint.contains("_onInput_") {
        "input".to_string()
    } else if wasm_entrypoint.contains("_onChange_") {
        "change".to_string()
    } else if wasm_entrypoint.contains("_onSubmit_") {
        "submit".to_string()
    } else {
        "event".to_string()
    }
}

// Converts Wex event trigger names to DOM event names.
fn dom_event_from_trigger(trigger: &str) -> String {
    match trigger {
        "onClick" => "click".to_string(),
        "onInput" => "input".to_string(),
        "onChange" => "change".to_string(),
        "onSubmit" => "submit".to_string(),
        value => value.to_string(),
    }
}

// Builds dispatch bindings that replace keyed-list runtime row state.
fn row_input_dispatch_bindings<'a>(
    bindings: &'a BindingPlan,
    patch: &'a PatchPlan,
) -> impl Iterator<Item = RuntimeDispatchBinding> + 'a {
    bindings
        .bindings
        .iter()
        .filter(|binding| is_event_binding(&binding.name))
        .flat_map(move |binding| {
            patch.keyed_lists.iter().filter_map(move |list| {
                if list.row_input_payload.is_empty() {
                    return None;
                }
                Some(RuntimeDispatchBinding {
                    render_node_id: binding.render_node_id,
                    event: event_from_binding(&binding.wasm_entrypoint),
                    wasm_entrypoint: format!(
                        "{}_keyed_list_n{}_runtime_descriptor",
                        bindings.component_name, list.target_node_id.0
                    ),
                    patch_host_binding: list.host_binding.clone(),
                    payload: Some(list.row_input_payload.clone()),
                    runtime_state_replace_entrypoint: Some(format!(
                        "{}_keyed_list_n{}_replace_runtime_rows",
                        bindings.component_name, list.target_node_id.0
                    )),
                })
            })
        })
}

// Identifies concrete DOM event binding capability names.
fn is_event_binding(name: &str) -> bool {
    matches!(
        name,
        "click.event" | "input.event" | "change.event" | "submit.event"
    )
}

// Appends DOM handle policies as JSON.
fn emit_dom_handle_policies(json: &mut String, handles: &[RuntimeDomHandlePolicy]) {
    json.push_str(r#""dom_handle_policies":["#);
    for (index, handle) in handles.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_str(json, "handle_id", &handle.handle_id);
        comma(json);
        field_u32(json, "render_node_id", handle.render_node_id.0);
        comma(json);
        field_str(json, "browser_surface", &handle.browser_surface);
        comma(json);
        field_str(json, "owner", &handle.owner);
        comma(json);
        field_str(json, "lifetime", &handle.lifetime);
        comma(json);
        field_bool(json, "opaque", handle.opaque);
        comma(json);
        field_bool(json, "exported", handle.exported);
        comma(json);
        field_str(json, "cleanup_binding", &handle.cleanup_binding);
        json.push('}');
    }
    json.push(']');
}

// Appends listener bindings as JSON.
fn emit_listener_bindings(json: &mut String, listeners: &[RuntimeListenerBinding]) {
    json.push_str(r#""listener_bindings":["#);
    for (index, listener) in listeners.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_u32(json, "render_node_id", listener.render_node_id.0);
        comma(json);
        field_str(json, "event", &listener.event);
        comma(json);
        field_str_array(json, "trigger_events", &listener.trigger_events);
        comma(json);
        field_str(json, "readiness_contract", &listener.readiness_contract);
        comma(json);
        field_str(json, "wasm_entrypoint", &listener.wasm_entrypoint);
        json.push('}');
    }
    json.push(']');
}

// Appends dispatch bindings as JSON.
fn emit_dispatch_bindings(json: &mut String, dispatches: &[RuntimeDispatchBinding]) {
    json.push_str(r#""dispatch_bindings":["#);
    for (index, dispatch) in dispatches.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_u32(json, "render_node_id", dispatch.render_node_id.0);
        comma(json);
        field_str(json, "event", &dispatch.event);
        comma(json);
        field_str(json, "wasm_entrypoint", &dispatch.wasm_entrypoint);
        comma(json);
        field_str(json, "patch_host_binding", &dispatch.patch_host_binding);
        if let Some(payload) = &dispatch.payload {
            comma(json);
            field_str(json, "payload", payload);
        }
        if let Some(replace_entrypoint) = &dispatch.runtime_state_replace_entrypoint {
            comma(json);
            field_str(json, "runtime_state_replace_entrypoint", replace_entrypoint);
        }
        json.push('}');
    }
    json.push(']');
}

// Appends keyed-list patch contracts as JSON.
fn emit_keyed_list_patches(json: &mut String, patches: &[RuntimeKeyedListPatch]) {
    json.push_str(r#""keyed_list_patches":["#);
    for (index, patch) in patches.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_u32(json, "render_node_id", patch.render_node_id.0);
        comma(json);
        field_str(json, "key_type", &patch.key_type);
        comma(json);
        field_str(json, "patch_host_binding", &patch.patch_host_binding);
        comma(json);
        field_str(json, "diff_strategy", &patch.diff_strategy);
        comma(json);
        field_str(json, "row_input_source", &patch.row_input_source);
        comma(json);
        field_str(json, "row_input_type", &patch.row_input_type);
        comma(json);
        field_str_array(json, "diff_ops", &patch.diff_ops);
        json.push('}');
    }
    json.push(']');
}

// Converts keyed-list op names to compact wire codes.
fn compact_keyed_list_op(op: &str) -> &str {
    match op {
        "insert" => "i",
        "delete" => "d",
        "move" => "m",
        "update" => "u",
        _ => op,
    }
}

// Appends cleanup bindings as JSON.
fn emit_cleanup_bindings(json: &mut String, cleanups: &[RuntimeCleanupBinding]) {
    json.push_str(r#""cleanup_bindings":["#);
    for (index, cleanup) in cleanups.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        json.push('{');
        field_u32(json, "render_node_id", cleanup.render_node_id.0);
        comma(json);
        field_str(json, "binding", &cleanup.binding);
        json.push('}');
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

// Appends a JSON boolean field name and value.
fn field_bool(json: &mut String, name: &str, value: bool) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(if value { "true" } else { "false" });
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

use crate::{patch_plan::PatchPlan, runtime_adapter::RuntimeAdapterPlan};

// Quality-lint const: BROWSER_HOST_ADAPTER_TEMPLATE.
const BROWSER_HOST_ADAPTER_TEMPLATE: &str = include_str!("browser_host_adapter_template.js");
// Quality-lint const: BROWSER_HOST_ADAPTER_MINIMAL_TEMPLATE.
const BROWSER_HOST_ADAPTER_MINIMAL_TEMPLATE: &str =
    include_str!("browser_host_adapter_minimal_template.js");
// Quality-lint const: BROWSER_HOST_ADAPTER_DIRECT_TEMPLATE.
const BROWSER_HOST_ADAPTER_DIRECT_TEMPLATE: &str =
    include_str!("browser_host_adapter_direct_template.js");

#[derive(Debug, Clone, PartialEq, Eq)]
/// Browser host adapter artifact plan for one component runtime boundary.
pub struct BrowserHostAdapterPlan {
    pub component_name: String,
    pub schema_version: String,
    pub host_module: String,
    pub core_js_required: bool,
    /// Optional direct host path for one event and one patch operation.
    pub direct_host: Option<DirectHostPlan>,
    /// Whether keyed-list DOM patch support must be emitted.
    pub keyed_list_patch_required: bool,
    /// Whether host-to-Wasm memory payload encoding/decoding must be emitted.
    pub wasm_memory_payload_required: bool,
    pub imports: Vec<BrowserHostImportPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Direct browser host specialization for one Wasm handler and one DOM patch.
pub struct DirectHostPlan {
    /// Render node id that owns the event listener.
    pub listener_node_id: u32,
    /// DOM event name.
    pub event_name: String,
    /// Wasm export called by the event.
    pub wasm_entrypoint: String,
    /// Render node patched after the handler returns.
    pub patch_target_node_id: u32,
    /// Compact patch operation kind.
    pub patch_kind: String,
    /// Attribute or property name used by the patch.
    pub patch_name: String,
    /// Literal or handler-result placeholder patched into the DOM.
    pub patch_value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Host import signature exposed to generated Wasm/runtime code.
pub struct BrowserHostImportPlan {
    pub name: String,
    pub params: Vec<String>,
}

/// Plans the minimal browser host API needed by the runtime adapter.
pub fn plan_browser_host_adapter(runtime: &RuntimeAdapterPlan) -> BrowserHostAdapterPlan {
    plan_browser_host_adapter_inner(runtime, None)
}

/// Plans a browser host API and enables direct-host specialization when possible.
pub fn plan_browser_host_adapter_with_patch(
    runtime: &RuntimeAdapterPlan,
    patch: &PatchPlan,
) -> BrowserHostAdapterPlan {
    plan_browser_host_adapter_inner(runtime, direct_host_plan(runtime, patch))
}

// Plans the host adapter with an optional direct-host specialization.
fn plan_browser_host_adapter_inner(
    runtime: &RuntimeAdapterPlan,
    direct_host: Option<DirectHostPlan>,
) -> BrowserHostAdapterPlan {
    let keyed_list_patch_required = !runtime.keyed_list_patches.is_empty();
    let wasm_memory_payload_required = keyed_list_patch_required
        || runtime.dispatch_bindings.iter().any(|binding| {
            binding.payload.is_some() || binding.runtime_state_replace_entrypoint.is_some()
        });
    let mut imports = vec![
        import("listener_attach", &["render_node_id:u32", "event_id:u32"]),
        import("wasm_ensure_ready", &["entrypoint_id:u32"]),
        import("handler_dispatch", &["entrypoint_id:u32"]),
        import("dom_apply_patch_batch", &["patch_binding_id:u32"]),
    ];
    if keyed_list_patch_required {
        imports.push(import(
            "dom_apply_keyed_list_patch",
            &[
                "render_node_id:u32",
                "key_type_id:u32",
                "payload_ptr:u32",
                "payload_len:u32",
            ],
        ));
    }
    imports.extend([
        import("listener_detach", &["render_node_id:u32", "event_id:u32"]),
        import("component_unmount", &["render_node_id:u32"]),
    ]);

    BrowserHostAdapterPlan {
        component_name: runtime.component_name.clone(),
        schema_version: "wex.browser-host-adapter.v1".to_string(),
        host_module: "wex_browser_host".to_string(),
        core_js_required: false,
        direct_host,
        keyed_list_patch_required,
        wasm_memory_payload_required,
        imports,
    }
}

// Detects the safe subset that can skip runtime and patch manifests.
fn direct_host_plan(runtime: &RuntimeAdapterPlan, patch: &PatchPlan) -> Option<DirectHostPlan> {
    if !runtime.keyed_list_patches.is_empty() {
        return None;
    }
    if runtime.dispatch_bindings.iter().any(|binding| {
        binding.payload.is_some() || binding.runtime_state_replace_entrypoint.is_some()
    }) {
        return None;
    }
    if runtime.listener_bindings.len() != 1
        || runtime.dispatch_bindings.len() != 1
        || patch.buffers.len() != 1
    {
        return None;
    }
    let listener = &runtime.listener_bindings[0];
    let dispatch = &runtime.dispatch_bindings[0];
    let buffer = &patch.buffers[0];
    if listener.render_node_id != dispatch.render_node_id
        || listener.render_node_id != buffer.target_node_id
        || buffer.ops.len() != 1
    {
        return None;
    }
    let op = &buffer.ops[0];
    if op.op != "set_text" && op.op != "set_attribute" {
        return None;
    }
    Some(DirectHostPlan {
        listener_node_id: listener.render_node_id.0,
        event_name: listener.event.clone(),
        wasm_entrypoint: dispatch.wasm_entrypoint.clone(),
        patch_target_node_id: op.target_node_id.0,
        patch_kind: compact_direct_patch_kind(&op.op).to_string(),
        patch_name: op.name.clone(),
        patch_value: op.value.clone(),
    })
}

/// Emits the compact browser host adapter JavaScript artifact.
pub fn emit_browser_host_adapter_js(plan: &BrowserHostAdapterPlan) -> String {
    let imports = plan
        .imports
        .iter()
        .map(|import| import.name.as_str())
        .collect::<Vec<_>>()
        .join(" ");
    let params = plan
        .imports
        .iter()
        .flat_map(|import| import.params.iter().map(String::as_str))
        .collect::<std::collections::BTreeSet<_>>()
        .into_iter()
        .collect::<Vec<_>>()
        .join(" ");
    let component_name = escape_js_string(&plan.component_name);
    let runtime_file = escape_js_string(&format!("{}.runtimec.json", plan.component_name));
    let patch_file = escape_js_string(&format!("{}.patchc.json", plan.component_name));
    let template = if plan.direct_host.is_some() {
        BROWSER_HOST_ADAPTER_DIRECT_TEMPLATE
    } else if plan.keyed_list_patch_required || plan.wasm_memory_payload_required {
        BROWSER_HOST_ADAPTER_TEMPLATE
    } else {
        BROWSER_HOST_ADAPTER_MINIMAL_TEMPLATE
    };
    let mut emitted = template
        .replace(
            "__WEX_SCHEMA_VERSION__",
            &escape_js_string(&plan.schema_version),
        )
        .replace("__WEX_COMPONENT_NAME__", &component_name)
        .replace("__WEX_HOST_MODULE__", &escape_js_string(&plan.host_module))
        .replace("__WEX_IMPORTS__", &imports)
        .replace("__WEX_PARAMS__", &params)
        .replace("__WEX_RUNTIME_FILE__", &runtime_file)
        .replace("__WEX_PATCH_FILE__", &patch_file);
    if let Some(direct_host) = &plan.direct_host {
        emitted = emitted
            .replace(
                "__WEX_DIRECT_LISTENER_NODE_ID__",
                &direct_host.listener_node_id.to_string(),
            )
            .replace(
                "__WEX_DIRECT_EVENT_NAME__",
                &escape_js_string(&direct_host.event_name),
            )
            .replace(
                "__WEX_DIRECT_WASM_ENTRYPOINT__",
                &escape_js_string(&direct_host.wasm_entrypoint),
            )
            .replace(
                "__WEX_DIRECT_PATCH_TARGET_NODE_ID__",
                &direct_host.patch_target_node_id.to_string(),
            )
            .replace(
                "__WEX_DIRECT_PATCH_KIND__",
                &escape_js_string(&direct_host.patch_kind),
            )
            .replace(
                "__WEX_DIRECT_PATCH_NAME__",
                &escape_js_string(&direct_host.patch_name),
            )
            .replace(
                "__WEX_DIRECT_PATCH_VALUE__",
                &escape_js_string(&direct_host.patch_value),
            );
    }
    emitted
}

// Converts verbose patch operation names to the direct host wire code.
fn compact_direct_patch_kind(op: &str) -> &str {
    if op == "set_text" {
        return "t";
    }
    if op == "set_attribute" {
        return "a";
    }
    op
}

// Creates a host import record with stable parameter text.
fn import(name: &str, params: &[&str]) -> BrowserHostImportPlan {
    BrowserHostImportPlan {
        name: name.to_string(),
        params: params.iter().map(|param| param.to_string()).collect(),
    }
}

// Escapes Rust strings before embedding them in generated JavaScript.
fn escape_js_string(value: &str) -> String {
    let mut escaped = String::new();
    for ch in value.chars() {
        match ch {
            '"' => escaped.push_str("\\\""),
            '\\' => escaped.push_str("\\\\"),
            '\n' => escaped.push_str("\\n"),
            '\r' => escaped.push_str("\\r"),
            '\t' => escaped.push_str("\\t"),
            _ => escaped.push(ch),
        }
    }
    escaped
}

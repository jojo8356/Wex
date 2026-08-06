//! Rust-first runtime primitives for Wex generated components.
//!
//! This crate deliberately models the runtime lifecycle without depending on a
//! JavaScript framework. Browser Web APIs are represented as host bindings that
//! a platform adapter can implement later.

#[derive(Debug, Clone, PartialEq, Eq)]
// Describes the host-facing runtime contract emitted for one component.
pub struct RuntimeAdapterPlan<'a> {
    pub component_name: &'a str,
    pub core_js_required: bool,
    pub wasm_loading: &'a str,
    pub trigger_events: &'a [&'a str],
    pub readiness_contract: &'a str,
    pub dom_handle_policies: &'a [RuntimeDomHandlePolicy<'a>],
    pub listener_bindings: &'a [RuntimeListenerBinding<'a>],
    pub dispatch_bindings: &'a [RuntimeDispatchBinding<'a>],
    pub keyed_list_patch_bindings: &'a [RuntimeKeyedListPatchBinding<'a>],
    pub cleanup_bindings: &'a [RuntimeCleanupBinding<'a>],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Defines how a DOM handle is owned and released by the runtime.
pub struct RuntimeDomHandlePolicy<'a> {
    pub handle_id: &'a str,
    pub render_node_id: u32,
    pub browser_surface: &'a str,
    pub owner: &'a str,
    pub lifetime: &'a str,
    pub opaque: bool,
    pub exported: bool,
    pub cleanup_binding: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Connects a rendered node event to a Wasm listener entrypoint.
pub struct RuntimeListenerBinding<'a> {
    pub render_node_id: u32,
    pub event: &'a str,
    pub wasm_entrypoint: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Connects an event dispatch to the host patch binding it must apply.
pub struct RuntimeDispatchBinding<'a> {
    pub render_node_id: u32,
    pub event: &'a str,
    pub wasm_entrypoint: &'a str,
    pub patch_host_binding: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Declares a keyed-list patch entrypoint and compact host binding.
pub struct RuntimeKeyedListPatchBinding<'a> {
    pub render_node_id: u32,
    pub key_type: &'a str,
    pub wasm_entrypoint: &'a str,
    pub patch_host_binding: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Declares cleanup work that must run when a render node is released.
pub struct RuntimeCleanupBinding<'a> {
    pub render_node_id: u32,
    pub binding: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Tracks runtime lifecycle counters for an active component instance.
pub struct RuntimeState {
    pub component_name: String,
    pub listeners_attached: usize,
    pub wasm_ready: bool,
    pub dispatched_handlers: usize,
    pub patch_batches_applied: usize,
    pub cleanup_bindings_ran: usize,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Reports retained runtime resources for leak-oriented tests.
pub struct RuntimeMemoryStats {
    pub dom_handles: usize,
    pub listeners: usize,
    pub patch_buffers: usize,
    pub retained_after_unmount: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Identifies one browser event dispatched into the runtime.
pub struct RuntimeEvent<'a> {
    pub render_node_id: u32,
    pub event: &'a str,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Runtime validation and dispatch failures surfaced to generated code.
pub enum RuntimeError {
    CoreJsRequired,
    UnsupportedLoadingStrategy(String),
    MissingTriggerEvent(String),
    InvalidReadinessContract(String),
    ListenerMissing {
        render_node_id: u32,
        event: String,
    },
    DispatchMissing {
        render_node_id: u32,
        event: String,
    },
    KeyedListPatchMissing {
        render_node_id: u32,
        key_type: String,
    },
    MissingCleanupBinding {
        render_node_id: u32,
        binding: String,
    },
    InvalidDomHandlePolicy {
        handle_id: String,
        reason: String,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
// Stable operation ids for host imports used by generated Wasm modules.
pub enum RuntimeHostOperation {
    AttachListener,
    EnsureWasmReady,
    DispatchHandler,
    ApplyPatchBatch,
    ApplyKeyedListPatch,
    DetachListener,
    UnmountComponent,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Describes one imported host function expected by the runtime.
pub struct RuntimeHostImport<'a> {
    pub module: &'a str,
    pub name: &'a str,
    pub operation: RuntimeHostOperation,
    pub params: &'a [&'a str],
    pub results: &'a [&'a str],
}

// Browser host abstraction used by tests and future platform adapters.
pub trait RuntimeHost {
    // Registers an event listener on a rendered node.
    fn attach_listener(&mut self, render_node_id: u32, event: &str);
    // Ensures the target Wasm entrypoint can run before dispatch.
    fn ensure_wasm_ready(&mut self, wasm_entrypoint: &str);
    // Invokes a generated Wasm handler entrypoint.
    fn dispatch_handler(&mut self, wasm_entrypoint: &str);
    // Applies a normal DOM patch batch through the host adapter.
    fn apply_patch_batch(&mut self, host_binding: &str);
    // Applies a compact keyed-list patch through the host adapter.
    fn apply_keyed_list_patch(&mut self, render_node_id: u32, key_type: &str, payload: &str);
    // Removes an event listener from a rendered node.
    fn detach_listener(&mut self, render_node_id: u32, event: &str);
    // Releases all host-side resources for a rendered node.
    fn unmount_component(&mut self, render_node_id: u32);
}

// Host import module name reserved for Wex browser adapters.
pub const RUNTIME_HOST_IMPORT_MODULE: &str = "wex_browser_host";

// Ordered host import table shared by compiler snapshots and runtime tests.
pub const RUNTIME_HOST_IMPORTS: &[RuntimeHostImport<'static>] = &[
    RuntimeHostImport {
        module: RUNTIME_HOST_IMPORT_MODULE,
        name: "listener_attach",
        operation: RuntimeHostOperation::AttachListener,
        params: &["render_node_id:u32", "event_id:u32"],
        results: &[],
    },
    RuntimeHostImport {
        module: RUNTIME_HOST_IMPORT_MODULE,
        name: "wasm_ensure_ready",
        operation: RuntimeHostOperation::EnsureWasmReady,
        params: &["entrypoint_id:u32"],
        results: &[],
    },
    RuntimeHostImport {
        module: RUNTIME_HOST_IMPORT_MODULE,
        name: "handler_dispatch",
        operation: RuntimeHostOperation::DispatchHandler,
        params: &["entrypoint_id:u32"],
        results: &[],
    },
    RuntimeHostImport {
        module: RUNTIME_HOST_IMPORT_MODULE,
        name: "dom_apply_patch_batch",
        operation: RuntimeHostOperation::ApplyPatchBatch,
        params: &["patch_binding_id:u32"],
        results: &[],
    },
    RuntimeHostImport {
        module: RUNTIME_HOST_IMPORT_MODULE,
        name: "dom_apply_keyed_list_patch",
        operation: RuntimeHostOperation::ApplyKeyedListPatch,
        params: &[
            "render_node_id:u32",
            "key_type_id:u32",
            "payload_ptr:u32",
            "payload_len:u32",
        ],
        results: &[],
    },
    RuntimeHostImport {
        module: RUNTIME_HOST_IMPORT_MODULE,
        name: "listener_detach",
        operation: RuntimeHostOperation::DetachListener,
        params: &["render_node_id:u32", "event_id:u32"],
        results: &[],
    },
    RuntimeHostImport {
        module: RUNTIME_HOST_IMPORT_MODULE,
        name: "component_unmount",
        operation: RuntimeHostOperation::UnmountComponent,
        params: &["render_node_id:u32"],
        results: &[],
    },
];

// Returns the stable host import table for generated Wasm modules.
pub fn runtime_host_imports() -> &'static [RuntimeHostImport<'static>] {
    RUNTIME_HOST_IMPORTS
}

#[derive(Debug)]
// Executes the validated runtime plan for one component instance.
pub struct RuntimeEngine<'a> {
    plan: RuntimeAdapterPlan<'a>,
    state: RuntimeState,
    memory: RuntimeMemoryTable,
}

// Implements lifecycle operations for a mounted runtime component.
impl<'a> RuntimeEngine<'a> {
    // Validates and mounts a component without touching a host adapter.
    pub fn mount(plan: RuntimeAdapterPlan<'a>) -> Result<Self, RuntimeError> {
        validate_plan(&plan)?;
        Ok(Self {
            state: RuntimeState {
                component_name: plan.component_name.to_string(),
                listeners_attached: plan.listener_bindings.len(),
                wasm_ready: false,
                dispatched_handlers: 0,
                patch_batches_applied: 0,
                cleanup_bindings_ran: 0,
            },
            memory: RuntimeMemoryTable::from_plan(&plan),
            plan,
        })
    }

    // Mounts a component and registers its listeners on the host.
    pub fn mount_with_host(
        plan: RuntimeAdapterPlan<'a>,
        host: &mut impl RuntimeHost,
    ) -> Result<Self, RuntimeError> {
        let engine = Self::mount(plan)?;
        for binding in engine.plan.listener_bindings {
            host.attach_listener(binding.render_node_id, binding.event);
        }
        Ok(engine)
    }

    // Dispatches an event through the runtime model without host calls.
    pub fn dispatch(&mut self, event: RuntimeEvent<'_>) -> Result<(), RuntimeError> {
        self.resolve_dispatch(event)?;
        ensure_wasm_ready(&mut self.state);
        self.memory.begin_patch_batch();
        self.memory.finish_patch_batch();
        self.state.dispatched_handlers += 1;
        self.state.patch_batches_applied += 1;
        Ok(())
    }

    // Dispatches an event through Wasm readiness, handler, and patch host calls.
    pub fn dispatch_with_host(
        &mut self,
        event: RuntimeEvent<'_>,
        host: &mut impl RuntimeHost,
    ) -> Result<(), RuntimeError> {
        let (wasm_entrypoint, patch_host_binding) = {
            let (listener, dispatch) = self.resolve_dispatch(event)?;
            (listener.wasm_entrypoint, dispatch.patch_host_binding)
        };

        ensure_wasm_ready(&mut self.state);
        self.memory.begin_patch_batch();
        host.ensure_wasm_ready(wasm_entrypoint);
        host.dispatch_handler(wasm_entrypoint);
        host.apply_patch_batch(patch_host_binding);
        self.memory.finish_patch_batch();
        self.state.dispatched_handlers += 1;
        self.state.patch_batches_applied += 1;
        Ok(())
    }

    // Dispatches an event and applies a compact keyed-list patch through the host.
    pub fn dispatch_keyed_list_patch_with_host(
        &mut self,
        event: RuntimeEvent<'_>,
        render_node_id: u32,
        key_type: &str,
        compact_payload: &str,
        host: &mut impl RuntimeHost,
    ) -> Result<(), RuntimeError> {
        let (wasm_entrypoint, keyed_render_node_id, keyed_key_type) = {
            let (listener, _dispatch) = self.resolve_dispatch(event)?;
            let keyed_list = self.resolve_keyed_list_patch(render_node_id, key_type)?;
            if keyed_list.wasm_entrypoint != listener.wasm_entrypoint {
                return Err(RuntimeError::KeyedListPatchMissing {
                    render_node_id,
                    key_type: key_type.to_string(),
                });
            }
            (
                listener.wasm_entrypoint,
                keyed_list.render_node_id,
                keyed_list.key_type,
            )
        };

        ensure_wasm_ready(&mut self.state);
        self.memory.begin_patch_batch();
        host.ensure_wasm_ready(wasm_entrypoint);
        host.dispatch_handler(wasm_entrypoint);
        host.apply_keyed_list_patch(keyed_render_node_id, keyed_key_type, compact_payload);
        self.memory.finish_patch_batch();
        self.state.dispatched_handlers += 1;
        self.state.patch_batches_applied += 1;
        Ok(())
    }

    // Releases runtime-owned listeners, DOM handles, and patch buffers.
    pub fn unmount(&mut self) {
        self.state.cleanup_bindings_ran = self.plan.cleanup_bindings.len();
        self.state.listeners_attached = 0;
        self.memory.release_all();
    }

    // Runs declared host cleanup hooks before releasing runtime memory.
    pub fn unmount_with_host(&mut self, host: &mut impl RuntimeHost) {
        for cleanup in self.plan.cleanup_bindings {
            match cleanup.binding {
                "component.unmount" => host.unmount_component(cleanup.render_node_id),
                "listener.detach" => {
                    for listener in self
                        .plan
                        .listener_bindings
                        .iter()
                        .filter(|listener| listener.render_node_id == cleanup.render_node_id)
                    {
                        host.detach_listener(listener.render_node_id, listener.event);
                    }
                }
                _ => {}
            }
        }
        self.unmount();
    }

    // Returns the current lifecycle state for assertions and diagnostics.
    pub fn state(&self) -> &RuntimeState {
        &self.state
    }

    // Returns memory counters used to detect retained resources.
    pub fn memory_stats(&self) -> RuntimeMemoryStats {
        self.memory.stats()
    }

    // Matches an incoming event to its listener and dispatch binding pair.
    fn resolve_dispatch(
        &self,
        event: RuntimeEvent<'_>,
    ) -> Result<(&RuntimeListenerBinding<'a>, &RuntimeDispatchBinding<'a>), RuntimeError> {
        let listener = self
            .plan
            .listener_bindings
            .iter()
            .find(|binding| {
                binding.render_node_id == event.render_node_id && binding.event == event.event
            })
            .ok_or_else(|| RuntimeError::ListenerMissing {
                render_node_id: event.render_node_id,
                event: event.event.to_string(),
            })?;

        let dispatch = self
            .plan
            .dispatch_bindings
            .iter()
            .find(|binding| {
                binding.render_node_id == listener.render_node_id
                    && binding.event == listener.event
                    && binding.wasm_entrypoint == listener.wasm_entrypoint
            })
            .ok_or_else(|| RuntimeError::DispatchMissing {
                render_node_id: event.render_node_id,
                event: event.event.to_string(),
            })?;

        Ok((listener, dispatch))
    }

    // Finds the keyed-list patch binding for a rendered list node.
    fn resolve_keyed_list_patch(
        &self,
        render_node_id: u32,
        key_type: &str,
    ) -> Result<&RuntimeKeyedListPatchBinding<'a>, RuntimeError> {
        self.plan
            .keyed_list_patch_bindings
            .iter()
            .find(|binding| {
                binding.render_node_id == render_node_id && binding.key_type == key_type
            })
            .ok_or_else(|| RuntimeError::KeyedListPatchMissing {
                render_node_id,
                key_type: key_type.to_string(),
            })
    }
}

// Validates that a runtime plan can run without core JavaScript.
pub fn validate_plan(plan: &RuntimeAdapterPlan<'_>) -> Result<(), RuntimeError> {
    if plan.core_js_required {
        return Err(RuntimeError::CoreJsRequired);
    }
    if plan.wasm_loading != "defer_until_interactive" {
        return Err(RuntimeError::UnsupportedLoadingStrategy(
            plan.wasm_loading.to_string(),
        ));
    }
    for required in ["pointerdown", "focusin", "click"] {
        if !plan.trigger_events.contains(&required) {
            return Err(RuntimeError::MissingTriggerEvent(required.to_string()));
        }
    }
    if plan.readiness_contract != "wasm_ready_before_handler_dispatch" {
        return Err(RuntimeError::InvalidReadinessContract(
            plan.readiness_contract.to_string(),
        ));
    }
    if !plan.listener_bindings.is_empty()
        && !plan
            .cleanup_bindings
            .iter()
            .any(|cleanup| cleanup.binding == "component.unmount")
    {
        return Err(RuntimeError::MissingCleanupBinding {
            render_node_id: 0,
            binding: "component.unmount".to_string(),
        });
    }
    for listener in plan.listener_bindings {
        let has_detach = plan.cleanup_bindings.iter().any(|cleanup| {
            cleanup.binding == "listener.detach"
                && cleanup.render_node_id == listener.render_node_id
        });
        if !has_detach {
            return Err(RuntimeError::MissingCleanupBinding {
                render_node_id: listener.render_node_id,
                binding: "listener.detach".to_string(),
            });
        }
    }
    validate_dom_handle_policies(plan)?;
    Ok(())
}

// Enforces ownership and cleanup rules for DOM handles.
// Test helper: validate_dom_handle_policies.
fn validate_dom_handle_policies(plan: &RuntimeAdapterPlan<'_>) -> Result<(), RuntimeError> {
    if !plan.listener_bindings.is_empty() && plan.dom_handle_policies.is_empty() {
        return Err(RuntimeError::InvalidDomHandlePolicy {
            handle_id: "component-root".to_string(),
            reason: "interactive component must declare at least one DOM handle policy".to_string(),
        });
    }

    for handle in plan.dom_handle_policies {
        if handle.browser_surface != "Element" {
            return Err(invalid_dom_handle_policy(
                handle,
                "browser_surface must be Element",
            ));
        }
        if handle.owner != "ComponentInstance" {
            return Err(invalid_dom_handle_policy(
                handle,
                "owner must be ComponentInstance",
            ));
        }
        if handle.lifetime != "component" {
            return Err(invalid_dom_handle_policy(
                handle,
                "lifetime must be component",
            ));
        }
        if !handle.opaque {
            return Err(invalid_dom_handle_policy(handle, "handle must be opaque"));
        }
        if handle.exported {
            return Err(invalid_dom_handle_policy(
                handle,
                "handle must not be exported",
            ));
        }
        let cleanup_exists = plan.cleanup_bindings.iter().any(|cleanup| {
            cleanup.binding == handle.cleanup_binding
                && cleanup.render_node_id == handle.render_node_id
        });
        if !cleanup_exists {
            return Err(invalid_dom_handle_policy(
                handle,
                "cleanup binding must release the handle render node",
            ));
        }
    }

    Ok(())
}

// Builds a structured DOM-handle policy validation error.
// Test helper: invalid_dom_handle_policy.
fn invalid_dom_handle_policy(handle: &RuntimeDomHandlePolicy<'_>, reason: &str) -> RuntimeError {
    RuntimeError::InvalidDomHandlePolicy {
        handle_id: handle.handle_id.to_string(),
        reason: reason.to_string(),
    }
}

// Marks the runtime state as ready to dispatch Wasm handlers.
// Test helper: ensure_wasm_ready.
fn ensure_wasm_ready(state: &mut RuntimeState) {
    state.wasm_ready = true;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Represents one keyed child in a rendered list.
pub struct KeyedListItem<'a> {
    pub key: &'a str,
    pub html_template: &'a str,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Operation kind emitted by the keyed-list diff algorithm.
pub enum KeyedListPatchOpKind {
    Insert,
    Delete,
    Move,
    Update,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// One keyed-list patch operation sent to the host adapter.
pub struct KeyedListPatchOp<'a> {
    pub op: KeyedListPatchOpKind,
    pub key: &'a str,
    pub to_index: Option<usize>,
    pub html_template: Option<&'a str>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Validation errors for keyed-list diff input.
pub enum KeyedListDiffError {
    DuplicateOldKey(String),
    DuplicateNewKey(String),
}

// Computes a stable patch script between old and new keyed lists.
pub fn diff_keyed_list<'a>(
    old: &[KeyedListItem<'a>],
    new: &[KeyedListItem<'a>],
) -> Result<Vec<KeyedListPatchOp<'a>>, KeyedListDiffError> {
    validate_unique_keys(old, KeyedListDiffError::DuplicateOldKey)?;
    validate_unique_keys(new, KeyedListDiffError::DuplicateNewKey)?;

    let mut current = old.to_vec();
    let mut ops = Vec::new();

    for (new_index, new_item) in new.iter().enumerate() {
        match current.iter().position(|item| item.key == new_item.key) {
            Some(current_index) => {
                if current_index != new_index {
                    let item = current.remove(current_index);
                    current.insert(new_index, item);
                    ops.push(KeyedListPatchOp {
                        op: KeyedListPatchOpKind::Move,
                        key: new_item.key,
                        to_index: Some(new_index),
                        html_template: None,
                    });
                }

                if current[new_index].html_template != new_item.html_template {
                    current[new_index] = *new_item;
                    ops.push(KeyedListPatchOp {
                        op: KeyedListPatchOpKind::Update,
                        key: new_item.key,
                        to_index: None,
                        html_template: Some(new_item.html_template),
                    });
                }
            }
            None => {
                current.insert(new_index, *new_item);
                ops.push(KeyedListPatchOp {
                    op: KeyedListPatchOpKind::Insert,
                    key: new_item.key,
                    to_index: Some(new_index),
                    html_template: Some(new_item.html_template),
                });
            }
        }
    }

    let mut index = current.len();
    while index > 0 {
        index -= 1;
        let key = current[index].key;
        if !new.iter().any(|item| item.key == key) {
            current.remove(index);
            ops.push(KeyedListPatchOp {
                op: KeyedListPatchOpKind::Delete,
                key,
                to_index: None,
                html_template: None,
            });
        }
    }

    Ok(ops)
}

// Serializes keyed-list patches into an audit-friendly JSON payload.
pub fn keyed_list_patch_payload_json(ops: &[KeyedListPatchOp<'_>]) -> String {
    let mut json = String::from("[");
    for (index, op) in ops.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        json.push('{');
        json.push_str(r#""op":"#);
        push_json_string(&mut json, op.op.audit_name());
        json.push_str(r#","key":"#);
        push_json_string(&mut json, op.key);
        if let Some(to_index) = op.to_index {
            json.push_str(r#","to_index":"#);
            json.push_str(&to_index.to_string());
        }
        if let Some(html_template) = op.html_template {
            json.push_str(r#","html_template":"#);
            push_json_string(&mut json, html_template);
        }
        json.push('}');
    }
    json.push(']');
    json
}

// Serializes keyed-list patches into the compact runtime payload format.
pub fn keyed_list_patch_payload_compact_json(ops: &[KeyedListPatchOp<'_>]) -> String {
    let mut json = String::from("[");
    for (index, op) in ops.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        json.push('[');
        push_json_string(&mut json, op.op.compact_name());
        json.push(',');
        push_json_string(&mut json, op.key);
        match op.op {
            KeyedListPatchOpKind::Insert => {
                json.push(',');
                json.push_str(&op.to_index.unwrap_or(0).to_string());
                json.push(',');
                push_json_string(&mut json, op.html_template.unwrap_or(""));
            }
            KeyedListPatchOpKind::Delete => {}
            KeyedListPatchOpKind::Move => {
                json.push(',');
                json.push_str(&op.to_index.unwrap_or(0).to_string());
            }
            KeyedListPatchOpKind::Update => {
                json.push_str(",null,");
                push_json_string(&mut json, op.html_template.unwrap_or(""));
            }
        }
        json.push(']');
    }
    json.push(']');
    json
}

// Provides stable wire names for keyed-list patch operations.
impl KeyedListPatchOpKind {
    // Returns the verbose operation name used by audit payloads.
    fn audit_name(self) -> &'static str {
        match self {
            Self::Insert => "insert",
            Self::Delete => "delete",
            Self::Move => "move",
            Self::Update => "update",
        }
    }

    // Returns the compact operation code used by runtime payloads.
    fn compact_name(self) -> &'static str {
        match self {
            Self::Insert => "i",
            Self::Delete => "d",
            Self::Move => "m",
            Self::Update => "u",
        }
    }
}

// Ensures keyed-list diff input does not contain duplicate keys.
fn validate_unique_keys<'a>(
    items: &[KeyedListItem<'a>],
    duplicate: impl FnOnce(String) -> KeyedListDiffError + Copy,
) -> Result<(), KeyedListDiffError> {
    let mut seen: Vec<&str> = Vec::new();
    for item in items {
        if seen.contains(&item.key) {
            return Err(duplicate(item.key.to_string()));
        }
        seen.push(item.key);
    }
    Ok(())
}

// Appends a JSON string literal with the escaping needed by runtime payloads.
// Test helper: push_json_string.
fn push_json_string(json: &mut String, value: &str) {
    json.push('"');
    for ch in value.chars() {
        match ch {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            '\n' => json.push_str("\\n"),
            '\r' => json.push_str("\\r"),
            '\t' => json.push_str("\\t"),
            ch if ch.is_control() => {
                json.push_str("\\u");
                json.push_str(&format!("{:04x}", ch as u32));
            }
            ch => json.push(ch),
        }
    }
    json.push('"');
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Internal ownership table for handles, listeners, and patch buffers.
struct RuntimeMemoryTable {
    dom_handles: Vec<u32>,
    listeners: Vec<RuntimeListenerKey>,
    patch_buffers: usize,
    unmounted: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Identifies one listener retained by the runtime memory table.
struct RuntimeListenerKey {
    render_node_id: u32,
    event: String,
}

impl RuntimeMemoryTable {
    // Builds the memory table from the declared runtime plan.
    fn from_plan(plan: &RuntimeAdapterPlan<'_>) -> Self {
        let mut dom_handles = Vec::new();
        for handle in plan.dom_handle_policies {
            push_unique_u32(&mut dom_handles, handle.render_node_id);
        }

        Self {
            dom_handles,
            listeners: plan
                .listener_bindings
                .iter()
                .map(|listener| RuntimeListenerKey {
                    render_node_id: listener.render_node_id,
                    event: listener.event.to_string(),
                })
                .collect(),
            patch_buffers: 0,
            unmounted: false,
        }
    }

    // Reserves the single in-flight patch buffer tracked by the runtime model.
    fn begin_patch_batch(&mut self) {
        self.patch_buffers = 1;
    }

    // Releases the in-flight patch buffer after host patch application.
    fn finish_patch_batch(&mut self) {
        self.patch_buffers = 0;
    }

    // Releases all runtime-owned memory tracked for the component.
    fn release_all(&mut self) {
        self.listeners.clear();
        self.dom_handles.clear();
        self.patch_buffers = 0;
        self.unmounted = true;
    }

    // Converts internal memory ownership into public memory stats.
    fn stats(&self) -> RuntimeMemoryStats {
        RuntimeMemoryStats {
            dom_handles: self.dom_handles.len(),
            listeners: self.listeners.len(),
            patch_buffers: self.patch_buffers,
            retained_after_unmount: self.unmounted
                && (!self.dom_handles.is_empty()
                    || !self.listeners.is_empty()
                    || self.patch_buffers != 0),
        }
    }
}

// Pushes a numeric id only when it is not already present.
// Test helper: push_unique_u32.
fn push_unique_u32(values: &mut Vec<u32>, value: u32) {
    if !values.contains(&value) {
        values.push(value);
    }
}

// Compile-time sentinel proving the runtime crate is linked.
pub const RUNTIME_CRATE_READY: bool = true;

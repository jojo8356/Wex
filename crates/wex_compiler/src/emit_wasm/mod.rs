use std::path::{Path, PathBuf};

use crate::{ir::RenderComponent, wex_mir::WexMirComponent};

mod build;
mod json;
/// Builds a generated Rust runtime crate into a Wasm artifact.
pub use build::build_wasm_plan;
/// Emits Wasm plan metadata as a JSON compiler artifact.
pub use json::emit_wasm_plan_json;

#[derive(Debug, Clone, PartialEq, Eq)]
/// Generated Rust crate plan that will become the component Wasm runtime.
pub struct WasmPlan {
    /// Source component name.
    pub component_name: String,
    /// Generated Rust crate name.
    pub crate_name: String,
    /// Generated Cargo manifest contents.
    pub cargo_toml: String,
    /// Generated Rust library source.
    pub lib_rs: String,
    /// Runtime event handlers exported by the Wasm module.
    pub handlers: Vec<WasmHandlerPlan>,
    /// Keyed list runtime plans exported by the Wasm module.
    pub keyed_lists: Vec<WasmKeyedListPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Planned Wasm export for one interactive event handler.
pub struct WasmHandlerPlan {
    /// Wex event attribute name.
    pub event_name: String,
    /// Exported Wasm function name.
    pub entrypoint: String,
    /// Payload type expected by the handler.
    pub payload_type: String,
    /// Runtime effect boundary declared for the handler.
    pub effect: String,
    /// Render node id associated with the handler.
    pub render_node_id: u32,
    /// State cell mutated by the handler when present.
    pub state_mutation: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Planned Wasm exports and snapshots for one keyed dynamic list.
pub struct WasmKeyedListPlan {
    /// Render node id of the repeated template.
    pub render_node_id: u32,
    /// Key type used for reconciliation.
    pub key_type: String,
    /// Iterable expression displayed by the list.
    pub iterable: String,
    /// Wex type of the iterable expression.
    pub iterable_type: String,
    /// Component data source feeding the list rows.
    pub state_source: String,
    /// Wex type of the component data source.
    pub state_type: String,
    /// Local row binding name.
    pub item_binding: String,
    /// Wex type of each row item.
    pub item_type: String,
    /// Key expression used for stable row identity.
    pub key_expr: String,
    /// HTML template used for row snapshots.
    pub template_html: String,
    /// Initial snapshot key when available.
    pub snapshot_key: String,
    /// Initial snapshot HTML when available.
    pub snapshot_html: String,
    /// Initial compiled snapshot rows.
    pub snapshot_rows: Vec<WasmKeyedListSnapshotRow>,
    /// Export that produces compact keyed-list patches.
    pub diff_entrypoint: String,
    /// Rust function that wraps patch data for the host transport.
    pub transport_entrypoint: String,
    /// Per-handler functions that update in-memory keyed-list state.
    pub handler_state_entrypoints: Vec<String>,
    /// Per-handler functions that dispatch patches to the browser host.
    pub host_dispatch_entrypoints: Vec<String>,
    /// Per-handler exports that build descriptors from payload bytes.
    pub descriptor_entrypoints: Vec<String>,
    /// Per-handler exports that build descriptors from compiled state.
    pub no_arg_descriptor_entrypoints: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Static row emitted into a keyed-list Wasm snapshot.
pub struct WasmKeyedListSnapshotRow {
    /// Stable row key.
    pub key: String,
    /// HTML generated for the row.
    pub html: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Location of the compiled Wasm binary.
pub struct WasmBuildOutput {
    /// Path to the `.wasm` artifact produced by Cargo.
    pub wasm_path: PathBuf,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Error raised while planning or building the Wasm runtime crate.
pub enum WasmBuildError {
    /// The component has no runtime handlers to compile.
    NoHandlers { component_name: String },
    /// The MIR planner rejected the component before Wasm planning.
    MirInvalid { message: String },
    /// Filesystem or process IO failed.
    Io { message: String },
    /// Cargo failed while compiling the generated runtime crate.
    BuildFailed { status: Option<i32>, stderr: String },
}

/// Builds a Wasm plan from a checked render component.
pub fn plan_wasm(component: &RenderComponent) -> Result<WasmPlan, WasmBuildError> {
    let mir =
        crate::wex_mir::plan_wex_mir(component).map_err(|err| WasmBuildError::MirInvalid {
            message: err.message,
        })?;
    plan_wasm_from_wex_mir(&mir)
}

/// Builds an interactive Wasm plan from MIR and requires at least one handler.
pub fn plan_wasm_from_wex_mir(mir: &WexMirComponent) -> Result<WasmPlan, WasmBuildError> {
    if mir.handlers.is_empty() {
        return Err(WasmBuildError::NoHandlers {
            component_name: mir.component_name.clone(),
        });
    }

    let handlers = mir
        .handlers
        .iter()
        .enumerate()
        .map(|(index, handler)| plan_handler(&mir.component_name, index, handler))
        .collect::<Vec<_>>();
    let keyed_lists = mir
        .keyed_lists
        .iter()
        .map(|list| WasmKeyedListPlan {
            render_node_id: list.render_node_id.0,
            key_type: list.key_type.clone(),
            iterable: list.iterable.clone(),
            iterable_type: list.iterable_type.clone(),
            state_source: list.row_input_source.clone(),
            state_type: list.row_input_type.clone(),
            item_binding: list.item_binding.clone(),
            item_type: list.item_type.clone(),
            key_expr: list.key_expr.clone(),
            template_html: list.template_html.clone(),
            snapshot_key: list.snapshot_key.clone(),
            snapshot_html: list.snapshot_html.clone(),
            snapshot_rows: list
                .snapshot_rows
                .iter()
                .map(|row| WasmKeyedListSnapshotRow {
                    key: row.key.clone(),
                    html: row.html.clone(),
                })
                .collect(),
            diff_entrypoint: format!(
                "{}_keyed_list_n{}_compact_payload",
                mir.component_name, list.render_node_id.0
            ),
            transport_entrypoint: format!(
                "{}_keyed_list_n{}_transport_from_snapshots",
                mir.component_name, list.render_node_id.0
            ),
            handler_state_entrypoints: handlers
                .iter()
                .map(|handler| {
                    format!(
                        "{}_keyed_list_n{}_dispatch_with_state",
                        handler.entrypoint, list.render_node_id.0
                    )
                })
                .collect(),
            host_dispatch_entrypoints: handlers
                .iter()
                .map(|handler| {
                    format!(
                        "{}_keyed_list_n{}_dispatch_to_host",
                        handler.entrypoint, list.render_node_id.0
                    )
                })
                .collect(),
            descriptor_entrypoints: handlers
                .iter()
                .map(|handler| {
                    format!(
                        "{}_keyed_list_n{}_descriptor_from_payload",
                        handler.entrypoint, list.render_node_id.0
                    )
                })
                .collect(),
            no_arg_descriptor_entrypoints: handlers
                .iter()
                .map(|handler| {
                    format!(
                        "{}_keyed_list_n{}_descriptor",
                        handler.entrypoint, list.render_node_id.0
                    )
                })
                .collect(),
        })
        .collect::<Vec<_>>();
    let crate_name = format!("{}_runtime", mir.component_name.to_ascii_lowercase());
    let cargo_toml = generated_cargo_toml(&crate_name, !keyed_lists.is_empty());
    let lib_rs = generated_lib_rs(&handlers, &keyed_lists);

    Ok(WasmPlan {
        component_name: mir.component_name.clone(),
        crate_name,
        cargo_toml,
        lib_rs,
        handlers,
        keyed_lists,
    })
}

/// Builds a static Wasm metadata plan for keyed lists without handler exports.
pub fn plan_static_wasm_from_wex_mir(mir: &WexMirComponent) -> WasmPlan {
    let crate_name = format!("{}_runtime", mir.component_name.to_ascii_lowercase());
    WasmPlan {
        component_name: mir.component_name.clone(),
        crate_name,
        cargo_toml: String::new(),
        lib_rs: String::new(),
        handlers: Vec::new(),
        keyed_lists: mir
            .keyed_lists
            .iter()
            .map(|list| WasmKeyedListPlan {
                render_node_id: list.render_node_id.0,
                key_type: list.key_type.clone(),
                iterable: list.iterable.clone(),
                iterable_type: list.iterable_type.clone(),
                state_source: list.row_input_source.clone(),
                state_type: list.row_input_type.clone(),
                item_binding: list.item_binding.clone(),
                item_type: list.item_type.clone(),
                key_expr: list.key_expr.clone(),
                template_html: list.template_html.clone(),
                snapshot_key: list.snapshot_key.clone(),
                snapshot_html: list.snapshot_html.clone(),
                snapshot_rows: list
                    .snapshot_rows
                    .iter()
                    .map(|row| WasmKeyedListSnapshotRow {
                        key: row.key.clone(),
                        html: row.html.clone(),
                    })
                    .collect(),
                diff_entrypoint: format!(
                    "{}_keyed_list_n{}_compact_payload",
                    mir.component_name, list.render_node_id.0
                ),
                transport_entrypoint: format!(
                    "{}_keyed_list_n{}_transport_from_snapshots",
                    mir.component_name, list.render_node_id.0
                ),
                handler_state_entrypoints: Vec::new(),
                host_dispatch_entrypoints: Vec::new(),
                descriptor_entrypoints: Vec::new(),
                no_arg_descriptor_entrypoints: Vec::new(),
            })
            .collect(),
    }
}

// Lowers one MIR handler into a stable Wasm export plan.
fn plan_handler(
    component_name: &str,
    index: usize,
    handler: &crate::wex_mir::WexMirHandler,
) -> WasmHandlerPlan {
    WasmHandlerPlan {
        event_name: handler.event_name.clone(),
        entrypoint: format!("{component_name}_{}_n{}", handler.event_name, index + 1),
        payload_type: handler.payload_type.clone(),
        effect: handler.effect.clone(),
        render_node_id: handler.render_node_id.0,
        state_mutation: handler
            .state_mutation
            .as_ref()
            .map(|mutation| mutation.state_name.clone()),
    }
}

// Generates the Cargo manifest used by the temporary runtime crate.
fn generated_cargo_toml(crate_name: &str, needs_runtime_dependency: bool) -> String {
    let mut manifest = format!(
        r#"[package]
name = "{crate_name}"
version = "0.1.0"
edition = "2021"
publish = false

[lib]
crate-type = ["cdylib"]

[workspace]

"#
    );

    if needs_runtime_dependency {
        manifest.push_str("[dependencies]\n");
        manifest.push_str("wex_runtime_wasm = { path = ");
        string_value(
            &mut manifest,
            &runtime_crate_path().to_string_lossy().replace('\\', "\\\\"),
        );
        manifest.push_str(" }\n\n");
    }

    manifest.push_str(
        r#"
[profile.release]
opt-level = "z"
lto = true
codegen-units = 1
panic = "abort"
strip = true
"#,
    );
    manifest
}

// Generates the Rust source for handler exports and keyed-list runtime helpers.
fn generated_lib_rs(handlers: &[WasmHandlerPlan], keyed_lists: &[WasmKeyedListPlan]) -> String {
    let mut source = String::from(
        r#"#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Runtime effect declared by a generated handler.
pub enum RuntimeEffect {
    /// Browser storage access.
    Storage,
    /// Component state mutation.
    State,
    /// Pure handler with no runtime effect.
    None,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Metadata describing a generated event handler export.
pub struct HandlerSpec {
    /// Event attribute name from the Wex source.
    pub event_name: &'static str,
    /// Payload type accepted by the handler.
    pub payload_type: &'static str,
    /// Runtime effect boundary required by the handler.
    pub effect: RuntimeEffect,
}

"#,
    );

    if !keyed_lists.is_empty() {
        source.push_str(
            r#"pub use wex_runtime_wasm::{
    diff_keyed_list, keyed_list_patch_payload_compact_json, KeyedListDiffError, KeyedListItem,
    RuntimeEngine, RuntimeError, RuntimeEvent, RuntimeHost,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Metadata describing a generated keyed-list runtime surface.
pub struct KeyedListSpec {
    /// Render node id of the repeated template.
    pub render_node_id: u32,
    /// Key type used for reconciliation.
    pub key_type: &'static str,
    /// Iterable expression backing the list.
    pub iterable: &'static str,
    /// Component data source used for rows.
    pub state_source: &'static str,
    /// Wex type of the component data source.
    pub state_type: &'static str,
    /// Row item binding name.
    pub item_binding: &'static str,
    /// Wex type of each row item.
    pub item_type: &'static str,
    /// Key expression used for stable row identity.
    pub key_expr: &'static str,
    /// HTML template used for row snapshots.
    pub template_html: &'static str,
    /// Initial snapshot key.
    pub snapshot_key: &'static str,
    /// Initial snapshot HTML.
    pub snapshot_html: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Borrowed keyed-list snapshot used by diff functions.
pub struct KeyedListSnapshot<'a> {
    /// Borrowed rows in current render order.
    pub rows: &'a [KeyedListItem<'a>],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Borrowed keyed-list state used by pure diff helpers.
pub struct KeyedListState<'a> {
    /// Current keyed-list snapshot.
    pub current: KeyedListSnapshot<'a>,
}

/// Constructors for borrowed keyed-list state.
impl<'a> KeyedListState<'a> {
    /// Creates a keyed-list state from a current snapshot.
    pub fn new(current: KeyedListSnapshot<'a>) -> Self {
        Self { current }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Owned row stored by the generated runtime state.
pub struct OwnedKeyedListItem {
    /// Stable row key.
    pub key: String,
    /// HTML template for the row.
    pub html_template: String,
}

/// Borrowing helpers for owned keyed-list rows.
impl OwnedKeyedListItem {
    /// Returns the row as the borrowed runtime representation.
    pub fn as_borrowed(&self) -> KeyedListItem<'_> {
        KeyedListItem {
            key: &self.key,
            html_template: &self.html_template,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Owned keyed-list state persisted across runtime dispatches.
pub struct OwnedKeyedListState {
    /// Current owned rows.
    pub current: Vec<OwnedKeyedListItem>,
}

/// Conversion and mutation helpers for owned keyed-list state.
impl OwnedKeyedListState {
    /// Copies a borrowed snapshot into owned runtime state.
    pub fn from_snapshot(snapshot: KeyedListSnapshot<'_>) -> Self {
        Self {
            current: snapshot
                .rows
                .iter()
                .map(|row| OwnedKeyedListItem {
                    key: row.key.to_string(),
                    html_template: row.html_template.to_string(),
                })
                .collect(),
        }
    }

    /// Replaces the current rows from a borrowed snapshot.
    pub fn replace_from_snapshot(&mut self, snapshot: KeyedListSnapshot<'_>) {
        *self = Self::from_snapshot(snapshot);
    }

    /// Borrows current rows for diffing.
    pub fn snapshot_rows(&self) -> Vec<KeyedListItem<'_>> {
        self.current
            .iter()
            .map(OwnedKeyedListItem::as_borrowed)
            .collect()
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Host transport payload for a keyed-list patch.
pub struct KeyedListPatchTransport {
    /// Render node id to patch.
    pub render_node_id: u32,
    /// Key type used by the list.
    pub key_type: &'static str,
    /// Compact JSON patch payload.
    pub compact_payload: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Error returned when writing a keyed-list descriptor fails.
pub enum KeyedListDescriptorError {
    /// Patch payload is larger than the static descriptor buffer.
    PayloadTooLarge,
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Error returned when parsing component data input from the host.
pub enum ComponentDataInputError {
    /// A row key was empty.
    EmptyKey,
    /// A payload row did not contain the key/html separator.
    MissingFieldSeparator,
}

/// Parses newline-separated keyed-list rows from host payload text.
pub fn parse_keyed_list_rows_payload(
    payload: &str,
) -> Result<Vec<KeyedListItem<'_>>, ComponentDataInputError> {
    let mut rows = Vec::new();
    for line in payload.lines().filter(|line| !line.is_empty()) {
        let Some((key, html_template)) = line.split_once('\t') else {
            return Err(ComponentDataInputError::MissingFieldSeparator);
        };
        if key.is_empty() {
            return Err(ComponentDataInputError::EmptyKey);
        }
        rows.push(KeyedListItem { key, html_template });
    }
    Ok(rows)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Parsed drag/drop payload provided by the browser host boundary.
pub struct DragDropKeyedListPayload<'a> {
    /// Render node id of the source keyed-list template.
    pub source_render_node_id: u32,
    /// Render node id of the target keyed-list template.
    pub target_render_node_id: u32,
    /// Stable card key.
    pub card_key: &'a str,
    /// HTML row used for insert operations.
    pub html_template: &'a str,
}

/// Parses host drag/drop payload text.
pub fn parse_drag_drop_keyed_list_payload(
    payload: &str,
) -> Result<DragDropKeyedListPayload<'_>, ComponentDataInputError> {
    let mut parts = payload.splitn(4, '\n');
    let source_render_node_id = parts
        .next()
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or(ComponentDataInputError::MissingFieldSeparator)?;
    let target_render_node_id = parts
        .next()
        .and_then(|value| value.parse::<u32>().ok())
        .ok_or(ComponentDataInputError::MissingFieldSeparator)?;
    let card_key = parts
        .next()
        .filter(|value| !value.is_empty())
        .ok_or(ComponentDataInputError::EmptyKey)?;
    let html_template = parts.next().unwrap_or("");
    Ok(DragDropKeyedListPayload {
        source_render_node_id,
        target_render_node_id,
        card_key,
        html_template,
    })
}

/// Maximum compact payload bytes stored in the generated descriptor buffer.
pub const WEX_KEYED_LIST_PAYLOAD_CAP: usize = 4096;
/// Shared descriptor `[node_id, key_type_id, payload_ptr, payload_len]`.
static mut WEX_KEYED_LIST_DESCRIPTOR: [u32; 4] = [0; 4];
/// Shared compact payload buffer referenced by the descriptor.
static mut WEX_KEYED_LIST_PAYLOAD: [u8; WEX_KEYED_LIST_PAYLOAD_CAP] =
    [0; WEX_KEYED_LIST_PAYLOAD_CAP];

/// Writes a compact keyed-list payload and returns a descriptor pointer.
pub fn write_keyed_list_descriptor(
    render_node_id: u32,
    key_type_id: u32,
    compact_payload: &str,
) -> Result<u32, KeyedListDescriptorError> {
    let bytes = compact_payload.as_bytes();
    if bytes.len() > WEX_KEYED_LIST_PAYLOAD_CAP {
        return Err(KeyedListDescriptorError::PayloadTooLarge);
    }
    unsafe {
        let payload_ptr = core::ptr::addr_of_mut!(WEX_KEYED_LIST_PAYLOAD) as *mut u8;
        core::ptr::copy_nonoverlapping(bytes.as_ptr(), payload_ptr, bytes.len());
        WEX_KEYED_LIST_DESCRIPTOR = [
            render_node_id,
            key_type_id,
            payload_ptr as u32,
            bytes.len() as u32,
        ];
        Ok(core::ptr::addr_of!(WEX_KEYED_LIST_DESCRIPTOR) as *const u32 as u32)
    }
}

/// Computes a drag/drop move patch for two keyed-list state slots.
pub fn drag_drop_keyed_list_descriptor_for_state(
    source_render_node_id: u32,
    source_rows: &[OwnedKeyedListItem],
    target_render_node_id: u32,
    target_rows: &[OwnedKeyedListItem],
    payload: DragDropKeyedListPayload<'_>,
) -> Option<(Vec<OwnedKeyedListItem>, Vec<OwnedKeyedListItem>, String)> {
    if source_render_node_id == target_render_node_id {
        return None;
    }

    let old_source_owned = source_rows.to_vec();
    let old_source = old_source_owned
        .iter()
        .map(OwnedKeyedListItem::as_borrowed)
        .collect::<Vec<_>>();
    let next_source_owned = source_rows
        .iter()
        .filter(|row| row.key != payload.card_key)
        .cloned()
        .collect::<Vec<_>>();
    let next_source = next_source_owned
        .iter()
        .map(OwnedKeyedListItem::as_borrowed)
        .collect::<Vec<_>>();
    let source_ops = diff_keyed_list(&old_source, &next_source).ok()?;
    let source_payload = keyed_list_patch_payload_compact_json(&source_ops);

    let old_target_owned = target_rows.to_vec();
    let old_target = old_target_owned
        .iter()
        .map(OwnedKeyedListItem::as_borrowed)
        .collect::<Vec<_>>();
    let mut next_target_owned = target_rows
        .iter()
        .filter(|row| row.key != payload.card_key)
        .cloned()
        .collect::<Vec<_>>();
    next_target_owned.push(OwnedKeyedListItem {
        key: payload.card_key.to_string(),
        html_template: payload.html_template.to_string(),
    });
    let next_target = next_target_owned
        .iter()
        .map(OwnedKeyedListItem::as_borrowed)
        .collect::<Vec<_>>();
    let target_ops = diff_keyed_list(&old_target, &next_target).ok()?;
    let target_payload = keyed_list_patch_payload_compact_json(&target_ops);

    let compact_payload = format!(
        "{}\t{}\n{}\t{}",
        source_render_node_id, source_payload, target_render_node_id, target_payload
    );
    Some((next_source_owned, next_target_owned, compact_payload))
}

#[derive(Clone, Debug, PartialEq, Eq)]
/// Error raised while dispatching keyed-list patches through the runtime host.
pub enum KeyedListRuntimeDispatchError {
    /// Keyed-list diffing failed.
    Diff(KeyedListDiffError),
    /// Runtime host dispatch failed.
    Runtime(RuntimeError),
}

/// Converts diff errors into dispatch errors.
impl From<KeyedListDiffError> for KeyedListRuntimeDispatchError {
    /// Wraps a diff error.
    fn from(error: KeyedListDiffError) -> Self {
        Self::Diff(error)
    }
}

/// Converts runtime host errors into dispatch errors.
impl From<RuntimeError> for KeyedListRuntimeDispatchError {
    /// Wraps a runtime host error.
    fn from(error: RuntimeError) -> Self {
        Self::Runtime(error)
    }
}

"#,
        );
        source.push_str(&component_data_state_source(keyed_lists));
    }

    let mut emitted_state_cells = std::collections::BTreeSet::new();
    for handler in handlers {
        if let Some(state_name) = &handler.state_mutation {
            if !emitted_state_cells.insert(state_name.clone()) {
                continue;
            }
            source.push_str(&format!(
                r#"static {state_cell}: std::sync::atomic::AtomicI32 =
    std::sync::atomic::AtomicI32::new(0);

"#,
                state_cell = state_cell_name(state_name),
            ));
        }
    }

    for handler in handlers {
        let handler_return_type = if handler.state_mutation.is_some() {
            " -> i32"
        } else {
            ""
        };
        let handler_body = if let Some(state_name) = &handler.state_mutation {
            format!(
                "    let _spec = {entrypoint}_SPEC;\n    {state_cell}.fetch_add(1, std::sync::atomic::Ordering::Relaxed) + 1\n",
                entrypoint = handler.entrypoint,
                state_cell = state_cell_name(state_name),
            )
        } else {
            format!(
                "    let _spec = {entrypoint}_SPEC;\n",
                entrypoint = handler.entrypoint
            )
        };
        source.push_str(&format!(
            r#"pub const {entrypoint}_SPEC: HandlerSpec = HandlerSpec {{
    event_name: "{event_name}",
    payload_type: "{payload_type}",
    effect: {effect},
}};

#[no_mangle]
pub extern "C" fn {entrypoint}(){handler_return_type} {{
{handler_body}}}

#[no_mangle]
pub extern "C" fn {entrypoint}_reset_state() {{
{handler_reset_body}}}

"#,
            entrypoint = handler.entrypoint,
            event_name = handler.event_name,
            payload_type = handler.payload_type,
            effect = runtime_effect_variant(&handler.effect),
            handler_return_type = handler_return_type,
            handler_body = handler_body,
            handler_reset_body = handler
                .state_mutation
                .as_ref()
                .map(|state_name| {
                    format!(
                        "    {state_cell}.store(0, std::sync::atomic::Ordering::Relaxed);\n",
                        state_cell = state_cell_name(state_name)
                    )
                })
                .unwrap_or_default(),
        ));
    }

    for list in keyed_lists {
        source.push_str(&format!(
            r#"
/// Metadata for this keyed-list diff export.
pub const {diff_entrypoint}_SPEC: KeyedListSpec = KeyedListSpec {{
    render_node_id: {render_node_id},
    key_type: "{key_type}",
    iterable: "{iterable}",
    state_source: "{state_source}",
    state_type: "{state_type}",
    item_binding: "{item_binding}",
    item_type: "{item_type}",
    key_expr: "{key_expr}",
    template_html: "{template_html}",
    snapshot_key: "{snapshot_key}",
    snapshot_html: "{snapshot_html}",
}};

/// Computes a compact patch payload from old and new keyed-list rows.
pub fn {diff_entrypoint}(
    old: &[KeyedListItem<'_>],
    new: &[KeyedListItem<'_>],
) -> Result<String, KeyedListDiffError> {{
    let ops = diff_keyed_list(old, new)?;
    Ok(keyed_list_patch_payload_compact_json(&ops))
}}

/// Wraps a keyed-list diff payload with transport metadata for the host.
pub fn {transport_entrypoint}(
    old: KeyedListSnapshot<'_>,
    new: KeyedListSnapshot<'_>,
) -> Result<KeyedListPatchTransport, KeyedListDiffError> {{
    Ok(KeyedListPatchTransport {{
        render_node_id: {diff_entrypoint}_SPEC.render_node_id,
        key_type: {diff_entrypoint}_SPEC.key_type,
        compact_payload: {diff_entrypoint}(old.rows, new.rows)?,
    }})
}}

"#,
            diff_entrypoint = list.diff_entrypoint,
            transport_entrypoint = list.transport_entrypoint,
            render_node_id = list.render_node_id,
            key_type = rust_string_fragment(&list.key_type),
            iterable = rust_string_fragment(&list.iterable),
            state_source = rust_string_fragment(&list.state_source),
            state_type = rust_string_fragment(&list.state_type),
            item_binding = rust_string_fragment(&list.item_binding),
            item_type = rust_string_fragment(&list.item_type),
            key_expr = rust_string_fragment(&list.key_expr),
            template_html = rust_string_fragment(&list.template_html),
            snapshot_key = rust_string_fragment(&list.snapshot_key),
            snapshot_html = rust_string_fragment(&list.snapshot_html),
        ));

        for (handler, handler_state_entrypoint) in
            handlers.iter().zip(list.handler_state_entrypoints.iter())
        {
            source.push_str(&format!(
                r#"pub fn {handler_state_entrypoint}<'a>(
    state: &mut KeyedListState<'a>,
    next: KeyedListSnapshot<'a>,
) -> Result<KeyedListPatchTransport, KeyedListDiffError> {{
    let transport = {transport_entrypoint}(state.current, next)?;
    state.current = next;
    Ok(transport)
}}

"#,
                handler_state_entrypoint = handler_state_entrypoint,
                transport_entrypoint = list.transport_entrypoint,
            ));

            let host_dispatch_entrypoint = format!(
                "{}_keyed_list_n{}_dispatch_to_host",
                handler.entrypoint, list.render_node_id
            );
            source.push_str(&format!(
                r#"pub fn {host_dispatch_entrypoint}<'a>(
    state: &mut KeyedListState<'a>,
    next: KeyedListSnapshot<'a>,
    runtime: &mut RuntimeEngine<'_>,
    host: &mut impl RuntimeHost,
) -> Result<KeyedListPatchTransport, KeyedListRuntimeDispatchError> {{
    let transport = {transport_entrypoint}(state.current, next)?;
    runtime.dispatch_keyed_list_patch_with_host(
        RuntimeEvent {{
            render_node_id: {handler_render_node_id},
            event: "{handler_event}",
        }},
        transport.render_node_id,
        transport.key_type,
        &transport.compact_payload,
        host,
    )?;
    state.current = next;
    Ok(transport)
}}

"#,
                host_dispatch_entrypoint = host_dispatch_entrypoint,
                transport_entrypoint = list.transport_entrypoint,
                handler_render_node_id = handler.render_node_id,
                handler_event = dom_event_from_handler(&handler.event_name),
            ));

            let descriptor_entrypoint = format!(
                "{}_keyed_list_n{}_descriptor_from_payload",
                handler.entrypoint, list.render_node_id
            );
            source.push_str(&format!(
                r#"#[no_mangle]
pub extern "C" fn {descriptor_entrypoint}(payload_ptr: u32, payload_len: u32) -> u32 {{
    let payload = unsafe {{
        core::slice::from_raw_parts(payload_ptr as *const u8, payload_len as usize)
    }};
    let Ok(payload) = core::str::from_utf8(payload) else {{
        return 0;
    }};
    write_keyed_list_descriptor({render_node_id}, 0, payload).unwrap_or(0)
}}

"#,
                descriptor_entrypoint = descriptor_entrypoint,
                render_node_id = list.render_node_id,
            ));

            let rows_descriptor_entrypoint = format!(
                "{}_keyed_list_n{}_descriptor_from_rows",
                handler.entrypoint, list.render_node_id
            );
            source.push_str(&format!(
                r#"#[no_mangle]
pub extern "C" fn {rows_descriptor_entrypoint}(payload_ptr: u32, payload_len: u32) -> u32 {{
    let payload = unsafe {{
        core::slice::from_raw_parts(payload_ptr as *const u8, payload_len as usize)
    }};
    let Ok(payload) = core::str::from_utf8(payload) else {{
        return 0;
    }};
    let Ok(new) = parse_keyed_list_rows_payload(payload) else {{
        return 0;
    }};
    let old: [KeyedListItem<'static>; 0] = [];
    let Ok(payload) = {diff_entrypoint}(&old, &new) else {{
        return 0;
    }};
    write_keyed_list_descriptor({render_node_id}, 0, &payload).unwrap_or(0)
}}

"#,
                rows_descriptor_entrypoint = rows_descriptor_entrypoint,
                diff_entrypoint = list.diff_entrypoint,
                render_node_id = list.render_node_id,
            ));

            let no_arg_descriptor_entrypoint = format!(
                "{}_keyed_list_n{}_descriptor",
                handler.entrypoint, list.render_node_id
            );
            source.push_str(&format!(
                r#"#[no_mangle]
pub extern "C" fn {no_arg_descriptor_entrypoint}() -> u32 {{
    let state = ComponentDataState::from_compiled();
    let old: [KeyedListItem<'static>; 0] = [];
    let new = state.{component_data_field}.current.rows;
    let Ok(payload) = {diff_entrypoint}(&old, &new) else {{
        return 0;
    }};
    write_keyed_list_descriptor({render_node_id}, 0, &payload).unwrap_or(0)
}}

"#,
                no_arg_descriptor_entrypoint = no_arg_descriptor_entrypoint,
                diff_entrypoint = list.diff_entrypoint,
                render_node_id = list.render_node_id,
                component_data_field = component_data_field_name(list),
            ));
        }
    }

    source
}

// Returns the workspace-relative path to the shared Wasm runtime crate.
fn runtime_crate_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../wex_runtime_wasm")
}

// Maps MIR effect names to generated Rust enum variants.
fn runtime_effect_variant(effect: &str) -> &'static str {
    match effect {
        "storage" => "RuntimeEffect::Storage",
        "state" => "RuntimeEffect::State",
        _ => "RuntimeEffect::None",
    }
}

// Converts a Wex state name into a generated atomic cell identifier.
fn state_cell_name(state_name: &str) -> String {
    format!(
        "WEX_STATE_{}",
        rust_ident_fragment(state_name).to_ascii_uppercase()
    )
}

// Converts Wex event handler names to browser DOM event names.
fn dom_event_from_handler(event_name: &str) -> &str {
    match event_name {
        "onClick" => "click",
        "onInput" => "input",
        "onChange" => "change",
        "onSubmit" => "submit",
        value => value,
    }
}

// Chooses initial row HTML for keyed-list snapshot generation.
fn snapshot_html_for_list(list: &WasmKeyedListPlan) -> String {
    if !list.snapshot_html.is_empty() {
        return list.snapshot_html.clone();
    }
    if !list.template_html.is_empty() {
        return list.template_html.clone();
    }
    let label = if list.item_type.is_empty() {
        "Generated"
    } else {
        list.item_type.as_str()
    };
    format!("<article>{label}</article>")
}

// Chooses an initial stable key for keyed-list snapshot generation.
fn snapshot_key_for_list(list: &WasmKeyedListPlan) -> String {
    if !list.snapshot_key.is_empty() {
        return list.snapshot_key.clone();
    }
    format!("{}-generated", list.item_binding)
}

// Produces at least one compiled snapshot row for generated keyed-list state.
fn snapshot_rows_for_list(list: &WasmKeyedListPlan) -> Vec<WasmKeyedListSnapshotRow> {
    if !list.snapshot_rows.is_empty() {
        return list.snapshot_rows.clone();
    }
    vec![WasmKeyedListSnapshotRow {
        key: snapshot_key_for_list(list),
        html: snapshot_html_for_list(list),
    }]
}

// Renders snapshot rows as a Rust array literal for generated source.
fn snapshot_rows_literal(list: &WasmKeyedListPlan) -> String {
    let rows = snapshot_rows_for_list(list);
    let items = rows
        .iter()
        .map(|row| {
            format!(
                r#"KeyedListItem {{ key: "{}", html_template: "{}" }}"#,
                rust_string_fragment(&row.key),
                rust_string_fragment(&row.html)
            )
        })
        .collect::<Vec<_>>()
        .join(", ");
    format!("[{items}]")
}

// Generates component data state helpers used by keyed-list runtime exports.
fn component_data_state_source(keyed_lists: &[WasmKeyedListPlan]) -> String {
    let mut source = String::new();
    source.push_str(
        r#"
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
/// Borrowed component data state compiled into the Wasm module.
pub struct ComponentDataState<'a> {
"#,
    );
    for list in keyed_lists {
        source.push_str(&format!(
            "    pub {}: KeyedListState<'a>,\n",
            component_data_field_name(list)
        ));
    }
    source.push_str("}\n\n");

    for list in keyed_lists {
        let rows = snapshot_rows_for_list(list);
        source.push_str(&format!(
            "/// Compiled snapshot rows for this keyed list.\npub const {}: [KeyedListItem<'static>; {}] = {};\n\n",
            compiled_rows_const_name(list),
            rows.len(),
            snapshot_rows_literal(list)
        ));
        source.push_str(&format!(
            r#"
/// Returns the compiled keyed-list snapshot.
pub fn {}() -> KeyedListSnapshot<'static> {{
    KeyedListSnapshot {{
        rows: &{},
    }}
}}

"#,
            compiled_snapshot_fn_name(list),
            compiled_rows_const_name(list)
        ));
    }

    source.push_str(
        r#"
/// Constructors for compiled component data state.
impl ComponentDataState<'static> {
    /// Creates component data state from compiled snapshots.
    pub fn from_compiled() -> Self {
        Self {
"#,
    );
    for list in keyed_lists {
        source.push_str(&format!(
            "            {}: KeyedListState::new({}()),\n",
            component_data_field_name(list),
            compiled_snapshot_fn_name(list)
        ));
    }
    source.push_str(
        r#"        }
    }
}

"#,
    );
    source.push_str(
        r#"
#[derive(Clone, Debug, PartialEq, Eq)]
/// Owned component runtime state persisted behind a mutex.
pub struct ComponentRuntimeState {
"#,
    );
    for list in keyed_lists {
        source.push_str(&format!(
            "    pub {}: OwnedKeyedListState,\n",
            component_data_field_name(list)
        ));
    }
    source.push_str("}\n\n");
    source.push_str(
        r#"
/// Constructors for owned component runtime state.
impl ComponentRuntimeState {
    /// Creates runtime state from compiled snapshots.
    pub fn from_compiled() -> Self {
        let compiled = ComponentDataState::from_compiled();
        Self {
"#,
    );
    for list in keyed_lists {
        source.push_str(&format!(
            "            {}: OwnedKeyedListState::from_snapshot(compiled.{}.current),\n",
            component_data_field_name(list),
            component_data_field_name(list)
        ));
    }
    source.push_str(
        r#"        }
    }
}

"#,
    );
    source.push_str(
        r#"
/// Lazily initialized component runtime state.
static WEX_COMPONENT_RUNTIME_STATE: std::sync::OnceLock<std::sync::Mutex<ComponentRuntimeState>> =
    std::sync::OnceLock::new();

/// Returns the shared runtime state cell.
fn component_runtime_state_cell() -> &'static std::sync::Mutex<ComponentRuntimeState> {
    WEX_COMPONENT_RUNTIME_STATE
        .get_or_init(|| std::sync::Mutex::new(ComponentRuntimeState::from_compiled()))
}

/// Locks the component runtime state for mutation.
pub fn component_runtime_state_mut() -> std::sync::MutexGuard<'static, ComponentRuntimeState> {
    component_runtime_state_cell()
        .lock()
        .expect("component runtime state lock must not be poisoned")
}

#[no_mangle]
/// Resets component runtime state to the compiled snapshot.
pub extern "C" fn wex_component_runtime_state_init() {
    let mut state = component_runtime_state_mut();
    *state = ComponentRuntimeState::from_compiled();
}

"#,
    );

    for list in keyed_lists {
        source.push_str(&format!(
            r#"
/// Reads current runtime rows for this keyed list.
pub fn {read_fn}(state: &ComponentRuntimeState) -> Vec<KeyedListItem<'_>> {{
    state.{field}.snapshot_rows()
}}

/// Replaces current runtime rows for this keyed list.
pub fn {replace_fn}(state: &mut ComponentRuntimeState, next: KeyedListSnapshot<'_>) {{
    state.{field}.replace_from_snapshot(next);
}}

/// Replaces current runtime rows from host payload text.
pub fn {replace_payload_fn}(payload: &str) -> u32 {{
    let Ok(next) = parse_keyed_list_rows_payload(payload) else {{
        return 0;
    }};
    let mut state = component_runtime_state_mut();
    {replace_fn}(&mut state, KeyedListSnapshot {{ rows: &next }});
    1
}}

#[no_mangle]
pub extern "C" fn {replace_export}(payload_ptr: u32, payload_len: u32) -> u32 {{
    let payload = unsafe {{
        core::slice::from_raw_parts(payload_ptr as *const u8, payload_len as usize)
    }};
    let Ok(payload) = core::str::from_utf8(payload) else {{
        return 0;
    }};
    {replace_payload_fn}(payload)
}}

#[no_mangle]
pub extern "C" fn {descriptor_export}() -> u32 {{
    let state = component_runtime_state_mut();
    let rows = {read_fn}(&state);
    let old: [KeyedListItem<'static>; 0] = [];
    let Ok(payload) = {diff_entrypoint}(&old, &rows) else {{
        return 0;
    }};
    write_keyed_list_descriptor({render_node_id}, 0, &payload).unwrap_or(0)
}}

"#,
            read_fn = runtime_state_read_fn_name(list),
            replace_fn = runtime_state_replace_fn_name(list),
            replace_payload_fn = runtime_state_replace_payload_fn_name(list),
            replace_export = runtime_state_replace_export_name(list),
            descriptor_export = runtime_state_descriptor_export_name(list),
            diff_entrypoint = list.diff_entrypoint,
            render_node_id = list.render_node_id,
            field = component_data_field_name(list)
        ));
    }
    source.push_str(&drag_drop_descriptor_export_source(keyed_lists));
    source
}

// Generates the component-level drag/drop export for keyed-list patches.
fn drag_drop_descriptor_export_source(keyed_lists: &[WasmKeyedListPlan]) -> String {
    if keyed_lists.is_empty() {
        return String::new();
    }

    let component = component_export_prefix(&keyed_lists[0]);
    let mut source = format!(
        r#"
#[no_mangle]
pub extern "C" fn {component}_drag_drop_keyed_list_descriptor(
    payload_ptr: u32,
    payload_len: u32,
) -> u32 {{
    let payload = unsafe {{
        core::slice::from_raw_parts(payload_ptr as *const u8, payload_len as usize)
    }};
    let Ok(payload) = core::str::from_utf8(payload) else {{
        return 0;
    }};
    let Ok(payload) = parse_drag_drop_keyed_list_payload(payload) else {{
        return 0;
    }};
    let mut state = component_runtime_state_mut();
    let compact_payload: Option<String> = match (payload.source_render_node_id, payload.target_render_node_id) {{
"#,
        component = component
    );

    for source_list in keyed_lists {
        for target_list in keyed_lists {
            if source_list.render_node_id == target_list.render_node_id {
                continue;
            }
            source.push_str(&format!(
                "        ({source_render_node_id}, {target_render_node_id}) => {{\n            let source_rows = state.{source_field}.current.clone();\n            let target_rows = state.{target_field}.current.clone();\n            drag_drop_keyed_list_descriptor_for_state({source_render_node_id}, &source_rows, {target_render_node_id}, &target_rows, payload)\n                .map(|(next_source, next_target, compact_payload)| {{\n                    state.{source_field}.current = next_source;\n                    state.{target_field}.current = next_target;\n                    compact_payload\n                }})\n        }},\n",
                source_render_node_id = source_list.render_node_id,
                target_render_node_id = target_list.render_node_id,
                source_field = component_data_field_name(source_list),
                target_field = component_data_field_name(target_list)
            ));
        }
    }

    source.push_str(
        r#"        _ => None,
    };
    let Some(compact_payload) = compact_payload else {
        return 0;
    };
    write_keyed_list_descriptor(0, 0, &compact_payload).unwrap_or(0)
}

"#,
    );
    source
}

// Generates the field name for one keyed-list state slot.
fn component_data_field_name(list: &WasmKeyedListPlan) -> String {
    format!("keyed_list_n{}", list.render_node_id)
}

// Generates the const name for compiled keyed-list snapshot rows.
fn compiled_rows_const_name(list: &WasmKeyedListPlan) -> String {
    format!("KEYED_LIST_N{}_COMPILED_ROWS", list.render_node_id)
}

// Generates the function name returning a compiled keyed-list snapshot.
fn compiled_snapshot_fn_name(list: &WasmKeyedListPlan) -> String {
    format!("keyed_list_n{}_compiled_snapshot", list.render_node_id)
}

// Generates the helper name that reads runtime keyed-list rows.
fn runtime_state_read_fn_name(list: &WasmKeyedListPlan) -> String {
    format!("keyed_list_n{}_runtime_rows", list.render_node_id)
}

// Generates the helper name that replaces runtime keyed-list rows.
fn runtime_state_replace_fn_name(list: &WasmKeyedListPlan) -> String {
    format!("replace_keyed_list_n{}_runtime_rows", list.render_node_id)
}

// Generates the helper name that replaces runtime rows from payload text.
fn runtime_state_replace_payload_fn_name(list: &WasmKeyedListPlan) -> String {
    format!(
        "replace_keyed_list_n{}_runtime_rows_payload",
        list.render_node_id
    )
}

// Generates the exported Wasm function name for replacing runtime rows.
fn runtime_state_replace_export_name(list: &WasmKeyedListPlan) -> String {
    format!(
        "{}_keyed_list_n{}_replace_runtime_rows",
        component_export_prefix(list),
        list.render_node_id
    )
}

// Generates the exported Wasm function name for current runtime descriptors.
fn runtime_state_descriptor_export_name(list: &WasmKeyedListPlan) -> String {
    format!(
        "{}_keyed_list_n{}_runtime_descriptor",
        component_export_prefix(list),
        list.render_node_id
    )
}

// Extracts the component prefix from a generated keyed-list entrypoint.
fn component_export_prefix(list: &WasmKeyedListPlan) -> &str {
    list.diff_entrypoint
        .split("_keyed_list_n")
        .next()
        .unwrap_or("Component")
}

// Escapes a value for insertion into generated Rust string literals.
fn rust_string_fragment(value: &str) -> String {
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

// Sanitizes a Wex identifier fragment for generated Rust identifiers.
fn rust_ident_fragment(value: &str) -> String {
    value
        .chars()
        .map(|ch| {
            if ch == '_' || ch.is_ascii_alphanumeric() {
                ch
            } else {
                '_'
            }
        })
        .collect()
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

use crate::{
    check::HandlerBinding,
    ir::{CheckedAttributeValue, NodeId, RenderComponent, RenderNode, RenderNodeKind},
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// Wex middle IR describing runtime behavior for one component.
pub struct WexMirComponent {
    /// Component name.
    pub component_name: String,
    /// Event handlers lowered to MIR.
    pub handlers: Vec<WexMirHandler>,
    /// Keyed lists lowered to MIR.
    pub keyed_lists: Vec<WexMirKeyedList>,
    /// Control-flow-like handler blocks.
    pub blocks: Vec<WexMirBasicBlock>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// MIR handler metadata and ownership contract.
pub struct WexMirHandler {
    /// Event attribute name.
    pub event_name: String,
    /// Handler payload type.
    pub payload_type: String,
    /// Runtime effect requested by the handler.
    pub effect: String,
    /// Render node id that owns the handler.
    pub render_node_id: NodeId,
    /// State mutation metadata when this handler mutates state.
    pub state_mutation: Option<WexMirStateMutation>,
    /// Runtime owner for the handler.
    pub ownership: String,
    /// Cleanup binding required when unmounting.
    pub cleanup_binding: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// State mutation target attached to a MIR handler.
pub struct WexMirStateMutation {
    /// State binding name.
    pub state_name: String,
    /// State type display.
    pub state_type: String,
    /// Assigned value expression display.
    pub value_expr: String,
    /// Text node updated from the handler result.
    pub text_node_id: Option<NodeId>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// MIR keyed-list patch contract.
pub struct WexMirKeyedList {
    /// Repeated render node id.
    pub render_node_id: NodeId,
    /// Key type used for reconciliation.
    pub key_type: String,
    /// Runtime owner for the list.
    pub ownership: String,
    /// Browser host patch binding.
    pub patch_binding: String,
    /// Iterable expression display.
    pub iterable: String,
    /// Iterable type display.
    pub iterable_type: String,
    /// Row input source expression.
    pub row_input_source: String,
    /// Row input source type.
    pub row_input_type: String,
    /// Row item binding.
    pub item_binding: String,
    /// Row item type.
    pub item_type: String,
    /// Stable key expression.
    pub key_expr: String,
    /// Row HTML template.
    pub template_html: String,
    /// Initial snapshot key.
    pub snapshot_key: String,
    /// Initial snapshot HTML.
    pub snapshot_html: String,
    /// Initial snapshot rows.
    pub snapshot_rows: Vec<WexMirKeyedListSnapshotRow>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Initial keyed-list row snapshot in MIR.
pub struct WexMirKeyedListSnapshotRow {
    /// Stable row key.
    pub key: String,
    /// Row HTML.
    pub html: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Basic block for one handler's runtime behavior.
pub struct WexMirBasicBlock {
    /// Block id.
    pub id: u32,
    /// Handler that owns the block.
    pub owner_handler: String,
    /// Ordered statements.
    pub statements: Vec<WexMirStatement>,
    /// Block terminator.
    pub terminator: WexMirTerminator,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// MIR statement executed by a handler block.
pub enum WexMirStatement {
    /// Reads the event payload.
    ReadEvent { payload_type: String },
    /// Dispatches the handler effect.
    DispatchEffect { effect: String },
    /// Queues a DOM patch batch for the host.
    QueuePatchBatch { render_node_id: NodeId },
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// MIR block terminator.
pub enum WexMirTerminator {
    /// Returns control to the browser host.
    ReturnToHost,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Error raised while planning Wex MIR.
pub struct WexMirError {
    /// Human-readable MIR planning error.
    pub message: String,
}

// Constructors for MIR planning errors.
impl WexMirError {
    // Creates a MIR planning error from an owned or borrowed message.
    fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

/// Builds Wex MIR from a checked render component.
pub fn plan_wex_mir(component: &RenderComponent) -> Result<WexMirComponent, WexMirError> {
    let interactive_nodes = collect_event_handler_nodes(&component.root);
    if component.handlers.len() != interactive_nodes.len() {
        return Err(WexMirError::new(format!(
            "Handler count mismatch for component `{}`: {} checked handlers, {} interactive nodes.",
            component.name,
            component.handlers.len(),
            interactive_nodes.len()
        )));
    }

    let handlers = component
        .handlers
        .iter()
        .zip(interactive_nodes)
        .map(|(handler, node)| wex_mir_handler(handler, node.node_id, &component.root))
        .collect::<Vec<_>>();
    let keyed_lists = collect_keyed_lists(&component.root)
        .into_iter()
        .map(wex_mir_keyed_list)
        .collect::<Vec<_>>();
    let blocks = handlers
        .iter()
        .enumerate()
        .map(|(index, handler)| wex_mir_block(index as u32, handler))
        .collect();

    Ok(WexMirComponent {
        component_name: component.name.clone(),
        handlers,
        keyed_lists,
        blocks,
    })
}

/// Emits Wex MIR as compact JSON for inspection.
pub fn emit_wex_mir_json(mir: &WexMirComponent) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "component_name", &mir.component_name);
    comma(&mut json);
    json.push_str(r#""handlers":["#);
    for (index, handler) in mir.handlers.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "event_name", &handler.event_name);
        comma(&mut json);
        field_str(&mut json, "payload_type", &handler.payload_type);
        comma(&mut json);
        field_str(&mut json, "effect", &handler.effect);
        comma(&mut json);
        field_u32(&mut json, "render_node_id", handler.render_node_id.0);
        comma(&mut json);
        match &handler.state_mutation {
            Some(mutation) => {
                json.push_str(r#""state_mutation":{"#);
                field_str(&mut json, "state_name", &mutation.state_name);
                comma(&mut json);
                field_str(&mut json, "state_type", &mutation.state_type);
                comma(&mut json);
                field_str(&mut json, "value_expr", &mutation.value_expr);
                comma(&mut json);
                match mutation.text_node_id {
                    Some(node_id) => field_u32(&mut json, "text_node_id", node_id.0),
                    None => json.push_str(r#""text_node_id":null"#),
                }
                json.push('}');
            }
            None => json.push_str(r#""state_mutation":null"#),
        }
        comma(&mut json);
        field_str(&mut json, "ownership", &handler.ownership);
        comma(&mut json);
        field_str(&mut json, "cleanup_binding", &handler.cleanup_binding);
        json.push('}');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""keyed_lists":["#);
    for (index, list) in mir.keyed_lists.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_u32(&mut json, "render_node_id", list.render_node_id.0);
        comma(&mut json);
        field_str(&mut json, "key_type", &list.key_type);
        comma(&mut json);
        field_str(&mut json, "ownership", &list.ownership);
        comma(&mut json);
        field_str(&mut json, "patch_binding", &list.patch_binding);
        comma(&mut json);
        field_str(&mut json, "iterable", &list.iterable);
        comma(&mut json);
        field_str(&mut json, "iterable_type", &list.iterable_type);
        comma(&mut json);
        field_str(&mut json, "row_input_source", &list.row_input_source);
        comma(&mut json);
        field_str(&mut json, "row_input_type", &list.row_input_type);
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
        json.push('}');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""blocks":["#);
    for (index, block) in mir.blocks.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_u32(&mut json, "id", block.id);
        comma(&mut json);
        field_str(&mut json, "owner_handler", &block.owner_handler);
        comma(&mut json);
        json.push_str(r#""statements":["#);
        for (statement_index, statement) in block.statements.iter().enumerate() {
            if statement_index > 0 {
                comma(&mut json);
            }
            emit_statement_json(&mut json, statement);
        }
        json.push(']');
        comma(&mut json);
        field_str(&mut json, "terminator", terminator_name(&block.terminator));
        json.push('}');
    }
    json.push_str("]}");
    json
}

// Lowers a checked handler binding and owner node into a MIR handler.
fn wex_mir_handler(
    handler: &HandlerBinding,
    render_node_id: NodeId,
    root: &RenderNode,
) -> WexMirHandler {
    WexMirHandler {
        event_name: handler.event_name.clone(),
        payload_type: handler.payload_type.clone(),
        effect: handler.effect.clone(),
        render_node_id,
        state_mutation: handler
            .state_mutation
            .as_ref()
            .map(|state_name| WexMirStateMutation {
                state_name: state_name.clone(),
                state_type: handler.state_mutation_type.clone().unwrap_or_default(),
                value_expr: handler.state_mutation_value.clone().unwrap_or_default(),
                text_node_id: find_text_node_for_state(root, state_name),
            }),
        ownership: "ComponentInstance".to_string(),
        cleanup_binding: "listener.detach".to_string(),
    }
}

// Finds the text node that displays a state value.
fn find_text_node_for_state(node: &RenderNode, state_name: &str) -> Option<NodeId> {
    if matches!(node.kind, RenderNodeKind::Text)
        && matches!(
            &node.text,
            Some(CheckedAttributeValue::Expr { display, .. }) if display == state_name
        )
    {
        return Some(node.node_id);
    }

    node.children
        .iter()
        .find_map(|child| find_text_node_for_state(child, state_name))
}

// Lowers a repeated render node into a keyed-list MIR contract.
fn wex_mir_keyed_list(node: &RenderNode) -> WexMirKeyedList {
    let repeat_source = node.repeat_source.as_ref();
    WexMirKeyedList {
        render_node_id: node.node_id,
        key_type: node
            .repeat_key
            .as_ref()
            .map(|key| key.type_name.clone())
            .unwrap_or_else(|| "Unknown".to_string()),
        ownership: "ComponentInstance".to_string(),
        patch_binding: "dom.apply_keyed_list_patch".to_string(),
        iterable: repeat_source
            .map(|source| source.iterable.clone())
            .unwrap_or_default(),
        iterable_type: repeat_source
            .map(|source| source.iterable_type.clone())
            .unwrap_or_default(),
        row_input_source: repeat_source
            .map(|source| source.state_source.clone())
            .unwrap_or_default(),
        row_input_type: repeat_source
            .map(|source| source.state_type.clone())
            .unwrap_or_default(),
        item_binding: repeat_source
            .map(|source| source.item_binding.clone())
            .unwrap_or_default(),
        item_type: repeat_source
            .map(|source| source.item_type.clone())
            .unwrap_or_default(),
        key_expr: repeat_source
            .map(|source| source.key_expr.clone())
            .unwrap_or_default(),
        template_html: repeat_source
            .map(|source| source.template_html.clone())
            .unwrap_or_default(),
        snapshot_key: repeat_source
            .map(|source| source.snapshot_key.clone())
            .unwrap_or_default(),
        snapshot_html: repeat_source
            .map(|source| source.snapshot_html.clone())
            .unwrap_or_default(),
        snapshot_rows: repeat_source
            .map(|source| {
                source
                    .snapshot_rows
                    .iter()
                    .map(|row| WexMirKeyedListSnapshotRow {
                        key: row.key.clone(),
                        html: row.html.clone(),
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

// Builds the default runtime block for a handler.
fn wex_mir_block(id: u32, handler: &WexMirHandler) -> WexMirBasicBlock {
    WexMirBasicBlock {
        id,
        owner_handler: handler.event_name.clone(),
        statements: vec![
            WexMirStatement::ReadEvent {
                payload_type: handler.payload_type.clone(),
            },
            WexMirStatement::DispatchEffect {
                effect: handler.effect.clone(),
            },
            WexMirStatement::QueuePatchBatch {
                render_node_id: handler.render_node_id,
            },
        ],
        terminator: WexMirTerminator::ReturnToHost,
    }
}

// Collects render nodes that own event handlers.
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

// Identifies DOM event attributes that own runtime handlers.
fn is_event_handler_attribute(name: &str) -> bool {
    matches!(name, "onClick" | "onInput" | "onChange" | "onSubmit")
}

// Collects repeated render nodes with stable keys.
fn collect_keyed_lists(node: &RenderNode) -> Vec<&RenderNode> {
    let mut nodes = Vec::new();
    if matches!(node.kind, RenderNodeKind::Repeated) && node.repeat_key.is_some() {
        nodes.push(node);
    }

    for child in &node.children {
        nodes.extend(collect_keyed_lists(child));
    }

    nodes
}

// Appends one MIR statement as JSON.
fn emit_statement_json(json: &mut String, statement: &WexMirStatement) {
    json.push('{');
    match statement {
        WexMirStatement::ReadEvent { payload_type } => {
            field_str(json, "kind", "read_event");
            comma(json);
            field_str(json, "payload_type", payload_type);
        }
        WexMirStatement::DispatchEffect { effect } => {
            field_str(json, "kind", "dispatch_effect");
            comma(json);
            field_str(json, "effect", effect);
        }
        WexMirStatement::QueuePatchBatch { render_node_id } => {
            field_str(json, "kind", "queue_patch_batch");
            comma(json);
            field_u32(json, "render_node_id", render_node_id.0);
        }
    }
    json.push('}');
}

// Converts MIR terminators to artifact string values.
fn terminator_name(terminator: &WexMirTerminator) -> &'static str {
    match terminator {
        WexMirTerminator::ReturnToHost => "return_to_host",
    }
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

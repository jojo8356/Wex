use crate::{
    ir::NodeId,
    wex_mir::{WexMirComponent, WexMirHandler},
};

#[derive(Debug, Clone, PartialEq, Eq)]
/// DOM patch plan derived from Wex MIR runtime behavior.
pub struct PatchPlan {
    /// Component name.
    pub component_name: String,
    /// Host-call batching strategy.
    pub batching_strategy: String,
    /// High-level patch operations per handler.
    pub ops: Vec<PatchOpPlan>,
    /// Compact patch buffers executed by the browser host.
    pub buffers: Vec<PatchBufferPlan>,
    /// Keyed-list patch contracts.
    pub keyed_lists: Vec<KeyedListPatchPlan>,
    /// Upper bound for patch operations in one interaction.
    pub max_ops_per_interaction: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// High-level patch operation attached to a handler.
pub struct PatchOpPlan {
    /// Render node that triggers or receives the patch.
    pub render_node_id: NodeId,
    /// Patch operation name.
    pub op: String,
    /// Event trigger.
    pub trigger: String,
    /// Browser host binding used by the operation.
    pub host_binding: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Reusable patch buffer for a handler interaction.
pub struct PatchBufferPlan {
    /// Stable buffer id.
    pub id: String,
    /// Event trigger that uses the buffer.
    pub trigger: String,
    /// Primary target node id.
    pub target_node_id: NodeId,
    /// Operations batched in the buffer.
    pub ops: Vec<PatchBufferOpPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Single operation inside a compact patch buffer.
pub struct PatchBufferOpPlan {
    /// Operation name.
    pub op: String,
    /// Target render node id.
    pub target_node_id: NodeId,
    /// Patched property or attribute name.
    pub name: String,
    /// Patched value or placeholder.
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Keyed-list DOM patch contract.
pub struct KeyedListPatchPlan {
    /// Stable keyed-list plan id.
    pub id: String,
    /// Repeated render node id.
    pub target_node_id: NodeId,
    /// Key type used for reconciliation.
    pub key_type: String,
    /// Browser host binding used for keyed-list patches.
    pub host_binding: String,
    /// Diffing strategy name.
    pub diff_strategy: String,
    /// Source expression for row input.
    pub row_input_source: String,
    /// Wex type for row input.
    pub row_input_type: String,
    /// Initial row input payload used by runtime tests and host ABI.
    pub row_input_payload: String,
    /// Supported keyed-list diff operations.
    pub diff_ops: Vec<KeyedListDiffOpPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Keyed-list diff operation schema.
pub struct KeyedListDiffOpPlan {
    /// Operation name.
    pub op: String,
    /// Key type expected by the operation.
    pub key_type: String,
    /// Payload fields required by the operation.
    pub fields: Vec<String>,
}

/// Builds a DOM patch plan from Wex MIR.
pub fn plan_patch_from_wex_mir(mir: &WexMirComponent) -> PatchPlan {
    let ops = mir
        .handlers
        .iter()
        .map(plan_handler_patch)
        .collect::<Vec<_>>();
    let buffers = mir
        .handlers
        .iter()
        .map(|handler| PatchBufferPlan {
            id: format!(
                "{}_{}_n{}",
                mir.component_name, handler.event_name, handler.render_node_id.0
            ),
            trigger: handler.event_name.clone(),
            target_node_id: handler.render_node_id,
            ops: handler_patch_buffer_ops(handler),
        })
        .collect::<Vec<_>>();
    let keyed_lists = mir
        .keyed_lists
        .iter()
        .map(|list| KeyedListPatchPlan {
            id: format!(
                "{}_keyed_list_n{}",
                mir.component_name, list.render_node_id.0
            ),
            target_node_id: list.render_node_id,
            key_type: list.key_type.clone(),
            host_binding: list.patch_binding.clone(),
            diff_strategy: "stable_keyed_dom_patch".to_string(),
            row_input_source: list.row_input_source.clone(),
            row_input_type: list.row_input_type.clone(),
            row_input_payload: keyed_list_row_input_payload(list),
            diff_ops: keyed_list_diff_ops(&list.key_type),
        })
        .collect::<Vec<_>>();

    PatchPlan {
        component_name: mir.component_name.clone(),
        batching_strategy: "single_host_call_per_interaction".to_string(),
        max_ops_per_interaction: ops.len() as u32,
        ops,
        buffers,
        keyed_lists,
    }
}

// Encodes keyed-list snapshot rows as newline-separated key/html payload text.
fn keyed_list_row_input_payload(list: &crate::wex_mir::WexMirKeyedList) -> String {
    list.snapshot_rows
        .iter()
        .map(|row| format!("{}\t{}", row.key, row.html))
        .collect::<Vec<_>>()
        .join("\n")
}

// Builds the high-level patch operation for one MIR handler.
fn plan_handler_patch(handler: &WexMirHandler) -> PatchOpPlan {
    PatchOpPlan {
        render_node_id: handler.render_node_id,
        op: "dispatch_effect_and_apply_visual_patch_batch".to_string(),
        trigger: handler.event_name.clone(),
        host_binding: "dom.apply_patch_batch".to_string(),
    }
}

// Builds compact patch buffer operations for one handler.
fn handler_patch_buffer_ops(handler: &WexMirHandler) -> Vec<PatchBufferOpPlan> {
    if let Some(text_node_id) = handler
        .state_mutation
        .as_ref()
        .and_then(|mutation| mutation.text_node_id)
    {
        return vec![PatchBufferOpPlan {
            op: "set_text".to_string(),
            target_node_id: text_node_id,
            name: "textContent".to_string(),
            value: patch_value_for_state_mutation(handler),
        }];
    }

    vec![PatchBufferOpPlan {
        op: "set_attribute".to_string(),
        target_node_id: handler.render_node_id,
        name: "data-wex-patched".to_string(),
        value: "true".to_string(),
    }]
}

// Chooses the browser-host placeholder used for a state mutation text patch.
fn patch_value_for_state_mutation(handler: &WexMirHandler) -> String {
    let Some(mutation) = &handler.state_mutation else {
        return "$handler_result".to_string();
    };
    if mutation.state_type == "String" && mutation.value_expr == "event.target.value" {
        "$event_value".to_string()
    } else if mutation.state_type == "String" && mutation.value_expr.contains('.') {
        "$event_row_text".to_string()
    } else if mutation.state_type == "String" && !mutation.value_expr.is_empty() {
        mutation.value_expr.clone()
    } else {
        "$handler_result".to_string()
    }
}

// Declares the supported keyed-list diff operation schemas.
fn keyed_list_diff_ops(key_type: &str) -> Vec<KeyedListDiffOpPlan> {
    [
        ("insert", &["key", "to_index", "html_template"][..]),
        ("delete", &["key"][..]),
        ("move", &["key", "to_index"][..]),
        ("update", &["key", "html_template"][..]),
    ]
    .into_iter()
    .map(|(op, fields)| KeyedListDiffOpPlan {
        op: op.to_string(),
        key_type: key_type.to_string(),
        fields: fields.iter().map(|field| field.to_string()).collect(),
    })
    .collect()
}

/// Serializes the verbose patch plan as compact JSON.
pub fn emit_patch_plan_json(plan: &PatchPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "component_name", &plan.component_name);
    comma(&mut json);
    field_str(&mut json, "batching_strategy", &plan.batching_strategy);
    comma(&mut json);
    field_u32(
        &mut json,
        "max_ops_per_interaction",
        plan.max_ops_per_interaction,
    );
    comma(&mut json);
    json.push_str(r#""ops":["#);
    for (index, op) in plan.ops.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_u32(&mut json, "render_node_id", op.render_node_id.0);
        comma(&mut json);
        field_str(&mut json, "op", &op.op);
        comma(&mut json);
        field_str(&mut json, "trigger", &op.trigger);
        comma(&mut json);
        field_str(&mut json, "host_binding", &op.host_binding);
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
        field_str(&mut json, "id", &list.id);
        comma(&mut json);
        field_u32(&mut json, "target_node_id", list.target_node_id.0);
        comma(&mut json);
        field_str(&mut json, "key_type", &list.key_type);
        comma(&mut json);
        field_str(&mut json, "host_binding", &list.host_binding);
        comma(&mut json);
        field_str(&mut json, "diff_strategy", &list.diff_strategy);
        comma(&mut json);
        field_str(&mut json, "row_input_source", &list.row_input_source);
        comma(&mut json);
        field_str(&mut json, "row_input_type", &list.row_input_type);
        comma(&mut json);
        field_str(&mut json, "row_input_payload", &list.row_input_payload);
        comma(&mut json);
        json.push_str(r#""diff_ops":["#);
        for (op_index, op) in list.diff_ops.iter().enumerate() {
            if op_index > 0 {
                comma(&mut json);
            }
            json.push('{');
            field_str(&mut json, "op", &op.op);
            comma(&mut json);
            field_str(&mut json, "key_type", &op.key_type);
            comma(&mut json);
            field_str_array(&mut json, "fields", &op.fields);
            json.push('}');
        }
        json.push(']');
        json.push('}');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""buffers":["#);
    for (index, buffer) in plan.buffers.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "id", &buffer.id);
        comma(&mut json);
        field_str(&mut json, "trigger", &buffer.trigger);
        comma(&mut json);
        field_u32(&mut json, "target_node_id", buffer.target_node_id.0);
        comma(&mut json);
        json.push_str(r#""ops":["#);
        for (op_index, op) in buffer.ops.iter().enumerate() {
            if op_index > 0 {
                comma(&mut json);
            }
            json.push('{');
            field_str(&mut json, "op", &op.op);
            comma(&mut json);
            field_u32(&mut json, "target_node_id", op.target_node_id.0);
            comma(&mut json);
            field_str(&mut json, "name", &op.name);
            comma(&mut json);
            field_str(&mut json, "value", &op.value);
            json.push('}');
        }
        json.push_str("]}");
    }
    json.push_str("]}");
    json
}

/// Serializes patch buffers in a compact host-facing JSON format.
pub fn emit_patch_buffer_compact_json(plan: &PatchPlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_u32(&mut json, "v", 1);
    comma(&mut json);
    field_str(&mut json, "c", &plan.component_name);
    comma(&mut json);
    json.push_str(r#""b":["#);
    for (index, buffer) in plan.buffers.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('[');
        string_value(&mut json, &buffer.id);
        comma(&mut json);
        string_value(&mut json, &buffer.trigger);
        comma(&mut json);
        json.push_str(&buffer.target_node_id.0.to_string());
        comma(&mut json);
        json.push('[');
        for (op_index, op) in buffer.ops.iter().enumerate() {
            if op_index > 0 {
                comma(&mut json);
            }
            json.push('[');
            string_value(&mut json, compact_op_name(&op.op));
            comma(&mut json);
            json.push_str(&op.target_node_id.0.to_string());
            comma(&mut json);
            string_value(&mut json, &op.name);
            comma(&mut json);
            string_value(&mut json, &op.value);
            json.push(']');
        }
        json.push(']');
        json.push(']');
    }
    json.push(']');
    comma(&mut json);
    json.push_str(r#""k":["#);
    for (index, list) in plan.keyed_lists.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('[');
        string_value(&mut json, &list.id);
        comma(&mut json);
        json.push_str(&list.target_node_id.0.to_string());
        comma(&mut json);
        string_value(&mut json, &list.key_type);
        comma(&mut json);
        string_value(&mut json, compact_keyed_list_binding(&list.host_binding));
        comma(&mut json);
        json.push('[');
        for (op_index, op) in list.diff_ops.iter().enumerate() {
            if op_index > 0 {
                comma(&mut json);
            }
            json.push('[');
            string_value(&mut json, compact_keyed_list_op(&op.op));
            comma(&mut json);
            json.push('[');
            for (field_index, field) in op.fields.iter().enumerate() {
                if field_index > 0 {
                    comma(&mut json);
                }
                string_value(&mut json, compact_keyed_list_field(field));
            }
            json.push(']');
            json.push(']');
        }
        json.push(']');
        json.push(']');
    }
    json.push(']');
    json.push('}');
    json
}

// Converts verbose patch op names to compact wire codes.
fn compact_op_name(op: &str) -> &str {
    match op {
        "set_attribute" => "a",
        "set_text" => "t",
        _ => op,
    }
}

// Converts keyed-list host binding names to compact wire codes.
fn compact_keyed_list_binding(binding: &str) -> &str {
    match binding {
        "dom.apply_keyed_list_patch" => "kl",
        _ => binding,
    }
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

// Converts keyed-list field names to compact wire codes.
fn compact_keyed_list_field(field: &str) -> &str {
    match field {
        "key" => "k",
        "to_index" => "t",
        "html_template" => "h",
        _ => field,
    }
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

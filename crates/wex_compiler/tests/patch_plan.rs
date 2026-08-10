use wex_compiler::{
    check_program, emit_patch_buffer_compact_json, emit_patch_plan_json,
    lower_program_to_render_ir, parse_source, plan_patch_from_wex_mir, plan_wex_mir, SourceFile,
};

// Test scenario: product_card_patch_plan_batches_dom_work.
#[test]
// Test helper: product_card_patch_plan_batches_dom_work.
fn product_card_patch_plan_batches_dom_work() {
    let patch = product_card_patch_plan();

    assert_eq!(patch.component_name, "ProductCard");
    assert_eq!(patch.batching_strategy, "single_host_call_per_interaction");
    assert_eq!(patch.max_ops_per_interaction, 1);
    assert_eq!(patch.ops.len(), 1);
    assert_eq!(patch.ops[0].host_binding, "dom.apply_patch_batch");
    assert_eq!(patch.ops[0].trigger, "onClick");
    assert!(patch.ops[0].render_node_id.0 > 0);
    assert_eq!(patch.buffers.len(), 1);
    assert_eq!(patch.buffers[0].target_node_id, patch.ops[0].render_node_id);
    assert_eq!(patch.buffers[0].ops.len(), 1);
    assert_eq!(patch.buffers[0].ops[0].op, "set_attribute");
    assert_eq!(patch.buffers[0].ops[0].name, "data-wex-patched");
    assert_eq!(patch.buffers[0].ops[0].value, "true");
    assert!(patch.keyed_lists.is_empty());
}

// Test scenario: state_assignment_patch_plan_sets_bound_text_from_handler_result.
#[test]
// Test helper: state_assignment_patch_plan_sets_bound_text_from_handler_result.
fn state_assignment_patch_plan_sets_bound_text_from_handler_result() {
    let patch = click_counter_patch_plan();

    assert_eq!(patch.buffers.len(), 1);
    assert_eq!(patch.buffers[0].ops.len(), 1);
    assert_eq!(patch.buffers[0].ops[0].op, "set_text");
    assert_eq!(patch.buffers[0].ops[0].name, "textContent");
    assert_eq!(patch.buffers[0].ops[0].value, "$handler_result");
    assert_ne!(
        patch.buffers[0].ops[0].target_node_id,
        patch.buffers[0].target_node_id
    );

    let compact = emit_patch_buffer_compact_json(&patch);
    assert!(compact.contains(r#""t""#));
    assert!(compact.contains(r#""$handler_result""#));
}

// Test scenario: event_value_string_state_patch_uses_event_value_placeholder.
#[test]
// Test helper: event_value_string_state_patch_uses_event_value_placeholder.
fn event_value_string_state_patch_uses_event_value_placeholder() {
    let patch = search_box_patch_plan();

    assert_eq!(patch.buffers.len(), 1);
    assert_eq!(patch.buffers[0].ops.len(), 1);
    assert_eq!(patch.buffers[0].ops[0].op, "set_text");
    assert_eq!(patch.buffers[0].ops[0].name, "textContent");
    assert_eq!(patch.buffers[0].ops[0].value, "$event_value");

    let compact = emit_patch_buffer_compact_json(&patch);
    assert!(compact.contains(r#""$event_value""#));
}

// Test scenario: patch_plan_json_is_machine_readable.
#[test]
// Test helper: patch_plan_json_is_machine_readable.
fn patch_plan_json_is_machine_readable() {
    let json = emit_patch_plan_json(&product_card_patch_plan());

    assert!(json.contains(r#""component_name":"ProductCard""#));
    assert!(json.contains(r#""batching_strategy":"single_host_call_per_interaction""#));
    assert!(json.contains(r#""max_ops_per_interaction":1"#));
    assert!(json.contains(r#""host_binding":"dom.apply_patch_batch""#));
    assert!(json.contains(r#""keyed_lists":["#));
    assert!(json.contains(r#""buffers":["#));
    assert!(json.contains(r#""op":"set_attribute""#));
    assert!(json.contains(r#""name":"data-wex-patched""#));
}

// Test scenario: compact_patch_buffer_is_smaller_than_audit_json.
#[test]
// Test helper: compact_patch_buffer_is_smaller_than_audit_json.
fn compact_patch_buffer_is_smaller_than_audit_json() {
    let patch = product_card_patch_plan();
    let audit_json = emit_patch_plan_json(&patch);
    let compact_json = emit_patch_buffer_compact_json(&patch);

    assert!(compact_json.contains(r#""v":1"#));
    assert!(compact_json.contains(r#""c":"ProductCard""#));
    assert!(compact_json.contains(r#""b":["#));
    assert!(compact_json.contains(r#""a""#));
    assert!(
        compact_json.len() < audit_json.len(),
        "compact patch buffer should be smaller than audit JSON"
    );
}

// Test scenario: product_list_patch_plan_declares_keyed_list_diff_contract.
#[test]
// Test helper: product_list_patch_plan_declares_keyed_list_diff_contract.
fn product_list_patch_plan_declares_keyed_list_diff_contract() {
    let patch = product_list_patch_plan();

    assert_eq!(patch.component_name, "ProductList");
    assert!(patch.ops.is_empty());
    assert!(patch.buffers.is_empty());
    assert_eq!(patch.keyed_lists.len(), 1);
    assert!(patch.keyed_lists[0].target_node_id.0 > 0);
    assert_eq!(patch.keyed_lists[0].key_type, "ProductId");
    assert_eq!(
        patch.keyed_lists[0].host_binding,
        "dom.apply_keyed_list_patch"
    );
    assert_eq!(patch.keyed_lists[0].diff_strategy, "stable_keyed_dom_patch");
    assert_eq!(
        patch.keyed_lists[0].row_input_source,
        "state ProductList products: Array<Product>"
    );
    assert_eq!(patch.keyed_lists[0].row_input_type, "Array<Product>");
    assert_eq!(patch.keyed_lists[0].diff_ops.len(), 4);
    assert_eq!(patch.keyed_lists[0].diff_ops[0].op, "insert");
    assert_eq!(
        patch.keyed_lists[0].diff_ops[0].fields,
        ["key", "to_index", "html_template"]
    );
    assert_eq!(patch.keyed_lists[0].diff_ops[1].op, "delete");
    assert_eq!(patch.keyed_lists[0].diff_ops[1].fields, ["key"]);
    assert_eq!(patch.keyed_lists[0].diff_ops[2].op, "move");
    assert_eq!(patch.keyed_lists[0].diff_ops[2].fields, ["key", "to_index"]);
    assert_eq!(patch.keyed_lists[0].diff_ops[3].op, "update");
    assert_eq!(
        patch.keyed_lists[0].diff_ops[3].fields,
        ["key", "html_template"]
    );
}

// Test scenario: product_list_patch_json_and_compact_buffer_declare_keyed_list.
#[test]
// Test helper: product_list_patch_json_and_compact_buffer_declare_keyed_list.
fn product_list_patch_json_and_compact_buffer_declare_keyed_list() {
    let patch = product_list_patch_plan();
    let audit_json = emit_patch_plan_json(&patch);
    let compact_json = emit_patch_buffer_compact_json(&patch);

    assert!(audit_json.contains(r#""keyed_lists":[{"id":"ProductList_keyed_list_n"#));
    assert!(audit_json.contains(r#""key_type":"ProductId""#));
    assert!(audit_json.contains(r#""diff_strategy":"stable_keyed_dom_patch""#));
    assert!(
        audit_json.contains(r#""row_input_source":"state ProductList products: Array<Product>""#)
    );
    assert!(audit_json.contains(r#""row_input_type":"Array<Product>""#));
    assert!(audit_json.contains(r#""diff_ops":[{"op":"insert""#));
    assert!(audit_json.contains(r#""fields":["key","to_index","html_template"]"#));
    assert!(audit_json.contains(r#""op":"delete""#));
    assert!(audit_json.contains(r#""op":"move""#));
    assert!(audit_json.contains(r#""op":"update""#));
    assert!(compact_json.contains(r#""b":[]"#));
    assert!(compact_json.contains(r#""k":[["ProductList_keyed_list_n"#));
    assert!(compact_json.contains(r#""ProductId""#));
    assert!(compact_json.contains(r#""kl""#));
    assert!(compact_json.contains(r#"["i",["k","t","h"]]"#));
    assert!(compact_json.contains(r#"["d",["k"]]"#));
    assert!(compact_json.contains(r#"["m",["k","t"]]"#));
    assert!(compact_json.contains(r#"["u",["k","h"]]"#));
}

// Test helper: product_card_patch_plan.
fn product_card_patch_plan() -> wex_compiler::PatchPlan {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let mir = plan_wex_mir(&render.components[0]).expect("wex mir");
    plan_patch_from_wex_mir(&mir)
}

// Test helper: product_list_patch_plan.
fn product_list_patch_plan() -> wex_compiler::PatchPlan {
    let source = SourceFile::new(
        "ProductList.wex",
        include_str!("../../../fixtures/ProductList.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let mir = plan_wex_mir(&render.components[0]).expect("wex mir");
    plan_patch_from_wex_mir(&mir)
}

// Test helper: click_counter_patch_plan.
fn click_counter_patch_plan() -> wex_compiler::PatchPlan {
    let source = SourceFile::new(
        "ClickCounter.wex",
        "page ClickCounter { state count: Int = 0 view { button(onClick: event => count = count + 1) { text(\"Increment\") } text(count) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let mir = plan_wex_mir(&render.components[0]).expect("wex mir");
    plan_patch_from_wex_mir(&mir)
}

// Test helper: search_box_patch_plan.
fn search_box_patch_plan() -> wex_compiler::PatchPlan {
    let source = SourceFile::new(
        "SearchBox.wex",
        "page SearchBox { state query: String = \"\" view { input(onInput: event => query = event.target.value, aria-label: \"Search\") text(query) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let mir = plan_wex_mir(&render.components[0]).expect("wex mir");
    plan_patch_from_wex_mir(&mir)
}

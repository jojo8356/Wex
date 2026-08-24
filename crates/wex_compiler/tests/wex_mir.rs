use wex_compiler::{
    check_program, emit_wex_mir_json, lower_program_to_render_ir, parse_source, plan_wasm,
    plan_wasm_from_wex_mir, plan_wex_mir, SourceFile,
};

// Test scenario: product_card_wex_mir_lists_interactive_handler.
#[test]
// Test helper: product_card_wex_mir_lists_interactive_handler.
fn product_card_wex_mir_lists_interactive_handler() {
    let mir = product_card_wex_mir();

    assert_eq!(mir.component_name, "ProductCard");
    assert_eq!(mir.handlers.len(), 1);
    assert_eq!(mir.handlers[0].event_name, "onClick");
    assert_eq!(mir.handlers[0].payload_type, "Event");
    assert_eq!(mir.handlers[0].effect, "storage");
    assert!(mir.handlers[0].render_node_id.0 > 0);
}

// Test scenario: product_card_wex_mir_declares_instance_ownership_and_cleanup.
#[test]
// Test helper: product_card_wex_mir_declares_instance_ownership_and_cleanup.
fn product_card_wex_mir_declares_instance_ownership_and_cleanup() {
    let mir = product_card_wex_mir();
    let handler = &mir.handlers[0];

    assert_eq!(handler.ownership, "ComponentInstance");
    assert_eq!(handler.cleanup_binding, "listener.detach");
}

// Test scenario: product_card_wex_mir_has_cfg_like_handler_block.
#[test]
// Test helper: product_card_wex_mir_has_cfg_like_handler_block.
fn product_card_wex_mir_has_cfg_like_handler_block() {
    let mir = product_card_wex_mir();

    assert_eq!(mir.blocks.len(), 1);
    let block = &mir.blocks[0];
    assert_eq!(block.id, 0);
    assert_eq!(block.owner_handler, "onClick");
    assert_eq!(block.statements.len(), 3);
    assert!(matches!(
        block.statements[0],
        wex_compiler::WexMirStatement::ReadEvent { .. }
    ));
    assert!(matches!(
        block.statements[1],
        wex_compiler::WexMirStatement::DispatchEffect { .. }
    ));
    assert!(matches!(
        block.statements[2],
        wex_compiler::WexMirStatement::QueuePatchBatch { .. }
    ));
    assert_eq!(
        block.terminator,
        wex_compiler::WexMirTerminator::ReturnToHost
    );
}

// Test scenario: wex_mir_json_is_machine_readable.
#[test]
// Test helper: wex_mir_json_is_machine_readable.
fn wex_mir_json_is_machine_readable() {
    let json = emit_wex_mir_json(&product_card_wex_mir());

    assert!(json.contains(r#""component_name":"ProductCard""#));
    assert!(json.contains(r#""event_name":"onClick""#));
    assert!(json.contains(r#""keyed_lists":["#));
    assert!(json.contains(r#""kind":"read_event""#));
    assert!(json.contains(r#""kind":"dispatch_effect""#));
    assert!(json.contains(r#""kind":"queue_patch_batch""#));
    assert!(json.contains(r#""terminator":"return_to_host""#));
}

// Test scenario: product_list_wex_mir_lists_keyed_repeated_nodes.
#[test]
// Test helper: product_list_wex_mir_lists_keyed_repeated_nodes.
fn product_list_wex_mir_lists_keyed_repeated_nodes() {
    let mir = product_list_wex_mir();

    assert_eq!(mir.component_name, "ProductList");
    assert!(mir.handlers.is_empty());
    assert_eq!(mir.keyed_lists.len(), 1);
    assert!(mir.keyed_lists[0].render_node_id.0 > 0);
    assert_eq!(mir.keyed_lists[0].key_type, "ProductId");
    assert_eq!(mir.keyed_lists[0].ownership, "ComponentInstance");
    assert_eq!(
        mir.keyed_lists[0].patch_binding,
        "dom.apply_keyed_list_patch"
    );
    assert_eq!(mir.keyed_lists[0].iterable, "products");
    assert_eq!(mir.keyed_lists[0].iterable_type, "Array<Product>");
    assert_eq!(
        mir.keyed_lists[0].row_input_source,
        "state ProductList products: Array<Product>"
    );
    assert_eq!(mir.keyed_lists[0].row_input_type, "Array<Product>");
    assert_eq!(mir.keyed_lists[0].item_binding, "product");
    assert_eq!(mir.keyed_lists[0].item_type, "Product");
    assert_eq!(mir.keyed_lists[0].key_expr, "product.id");
    assert_eq!(
        mir.keyed_lists[0].template_html,
        "<article data-wex-node-id=\"2\">{{product.name}}</article>"
    );
    assert_eq!(mir.keyed_lists[0].snapshot_key, "product-42");
    assert_eq!(
        mir.keyed_lists[0].snapshot_html,
        "<article data-wex-node-id=\"2\">Real Product</article>"
    );
    assert_eq!(mir.keyed_lists[0].snapshot_rows.len(), 2);
    assert_eq!(mir.keyed_lists[0].snapshot_rows[0].key, "product-42");
    assert_eq!(
        mir.keyed_lists[0].snapshot_rows[0].html,
        "<article data-wex-node-id=\"2\">Real Product</article>"
    );
    assert_eq!(mir.keyed_lists[0].snapshot_rows[1].key, "product-43");
    assert_eq!(
        mir.keyed_lists[0].snapshot_rows[1].html,
        "<article data-wex-node-id=\"2\">Second Product</article>"
    );
}

// Test scenario: product_list_wex_mir_json_declares_keyed_list_patch_contract.
#[test]
// Test helper: product_list_wex_mir_json_declares_keyed_list_patch_contract.
fn product_list_wex_mir_json_declares_keyed_list_patch_contract() {
    let json = emit_wex_mir_json(&product_list_wex_mir());

    assert!(json.contains(r#""component_name":"ProductList""#));
    assert!(json.contains(r#""keyed_lists":[{"render_node_id":"#));
    assert!(json.contains(r#""key_type":"ProductId""#));
    assert!(json.contains(r#""patch_binding":"dom.apply_keyed_list_patch""#));
    assert!(json.contains(r#""iterable":"products""#));
    assert!(json.contains(r#""iterable_type":"Array<Product>""#));
    assert!(json.contains(r#""row_input_source":"state ProductList products: Array<Product>""#));
    assert!(json.contains(r#""row_input_type":"Array<Product>""#));
    assert!(json.contains(r#""item_binding":"product""#));
    assert!(json.contains(r#""item_type":"Product""#));
    assert!(json.contains(r#""key_expr":"product.id""#));
    assert!(json.contains(
        r#""template_html":"<article data-wex-node-id=\"2\">{{product.name}}</article>""#
    ));
    assert!(json.contains(r#""snapshot_key":"product-42""#));
    assert!(json
        .contains(r#""snapshot_html":"<article data-wex-node-id=\"2\">Real Product</article>""#));
    assert!(json.contains(
        r#""snapshot_rows":[{"key":"product-42","html":"<article data-wex-node-id=\"2\">Real Product</article>"},{"key":"product-43","html":"<article data-wex-node-id=\"2\">Second Product</article>"}]"#
    ));
}

// Test scenario: wasm_plan_can_be_built_from_wex_mir.
#[test]
// Test helper: wasm_plan_can_be_built_from_wex_mir.
fn wasm_plan_can_be_built_from_wex_mir() {
    let component = product_card_render_component();
    let mir = plan_wex_mir(&component).expect("wex mir");
    let wasm_from_mir = plan_wasm_from_wex_mir(&mir).expect("wasm from mir");
    let wasm_from_component = plan_wasm(&component).expect("wasm from component");

    assert_eq!(wasm_from_mir.handlers, wasm_from_component.handlers);
    assert_eq!(wasm_from_mir.crate_name, "productcard_runtime");
}

// Test scenario: oninput_wex_mir_uses_input_event_handler.
#[test]
// Test helper: oninput_wex_mir_uses_input_event_handler.
fn oninput_wex_mir_uses_input_event_handler() {
    let mir = input_counter_wex_mir();

    assert_eq!(mir.component_name, "InputCounter");
    assert_eq!(mir.handlers.len(), 1);
    assert_eq!(mir.handlers[0].event_name, "onInput");
    assert_eq!(mir.handlers[0].payload_type, "Event");
    assert_eq!(mir.handlers[0].effect, "state");
    assert_eq!(
        mir.handlers[0]
            .state_mutation
            .as_ref()
            .map(|mutation| mutation.state_name.as_str()),
        Some("count")
    );
    assert_eq!(mir.blocks[0].owner_handler, "onInput");
}

// Test helper: product_card_wex_mir.
fn product_card_wex_mir() -> wex_compiler::WexMirComponent {
    let component = product_card_render_component();
    plan_wex_mir(&component).expect("wex mir")
}

// Test helper: product_list_wex_mir.
fn product_list_wex_mir() -> wex_compiler::WexMirComponent {
    let source = SourceFile::new(
        "ProductList.wex",
        include_str!("../../../fixtures/ProductList.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    plan_wex_mir(&render.components[0]).expect("wex mir")
}

// Test helper: product_card_render_component.
fn product_card_render_component() -> wex_compiler::RenderComponent {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    render.components[0].clone()
}

// Test helper: input_counter_wex_mir.
fn input_counter_wex_mir() -> wex_compiler::WexMirComponent {
    let source = SourceFile::new(
        "InputCounter.wex",
        "page InputCounter { state count: Int = 0 view { input(onInput: event => count += 1, aria-label: \"Filter\") text(count) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    plan_wex_mir(&render.components[0]).expect("wex mir")
}

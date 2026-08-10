use wex_compiler::{
    check_program, emit_runtime_adapter_compact_json, emit_runtime_adapter_json,
    lower_program_to_render_ir, parse_source, plan_bindings, plan_patch_from_wex_mir,
    plan_runtime_adapter, plan_wasm, plan_wasm_loading_manifest, plan_wex_mir, BindingPlan, NodeId,
    SourceFile, WasmLoadingManifest, WebApiBindingNeed, WexMirBasicBlock, WexMirComponent,
    WexMirHandler, WexMirKeyedList, WexMirKeyedListSnapshotRow, WexMirStatement, WexMirTerminator,
};

// Test scenario: product_card_runtime_adapter_declares_lazy_wasm_lifecycle.
#[test]
// Test helper: product_card_runtime_adapter_declares_lazy_wasm_lifecycle.
fn product_card_runtime_adapter_declares_lazy_wasm_lifecycle() {
    let plan = product_card_runtime_adapter_plan();

    assert_eq!(plan.component_name, "ProductCard");
    assert_eq!(plan.strategy, "rust_wasm_host_adapter");
    assert!(!plan.core_js_required);
    assert_eq!(plan.wasm_loading, "defer_until_interactive");
    assert_eq!(
        plan.trigger_events,
        [
            "pointerdown",
            "focusin",
            "click",
            "input",
            "change",
            "submit"
        ]
    );
    assert_eq!(
        plan.readiness_contract,
        "wasm_ready_before_handler_dispatch"
    );
    assert_eq!(
        plan.phases,
        [
            "attach_listeners",
            "ensure_wasm_ready",
            "dispatch_handler",
            "apply_patch_batch",
            "cleanup_listeners"
        ]
    );
    assert_eq!(plan.listener_bindings.len(), 1);
    assert_eq!(plan.dom_handle_policies.len(), 1);
    let handle = &plan.dom_handle_policies[0];
    assert_eq!(handle.handle_id, "ProductCard_root_handle");
    assert_eq!(handle.render_node_id, NodeId(17));
    assert_eq!(handle.browser_surface, "Element");
    assert_eq!(handle.owner, "ComponentInstance");
    assert_eq!(handle.lifetime, "component");
    assert!(handle.opaque);
    assert!(!handle.exported);
    assert_eq!(handle.cleanup_binding, "component.unmount");
    assert_eq!(plan.listener_bindings[0].event, "click");
    assert!(plan.listener_bindings[0]
        .wasm_entrypoint
        .starts_with("ProductCard_onClick_"));
    assert_eq!(plan.dispatch_bindings.len(), 1);
    assert!(plan.keyed_list_patches.is_empty());
    assert_eq!(plan.dispatch_bindings[0].event, "click");
    assert_eq!(
        plan.dispatch_bindings[0].patch_host_binding,
        "dom.apply_patch_batch"
    );
    assert!(plan
        .cleanup_bindings
        .iter()
        .any(|cleanup| cleanup.binding == "listener.detach"));
}

// Test scenario: runtime_adapter_json_is_machine_readable.
#[test]
// Test helper: runtime_adapter_json_is_machine_readable.
fn runtime_adapter_json_is_machine_readable() {
    let json = emit_runtime_adapter_json(&product_card_runtime_adapter_plan());

    assert!(json.contains(r#""schema_version":"wex.runtime-adapter.v1""#));
    assert!(json.contains(r#""core_js_required":false"#));
    assert!(json.contains(
        r#""trigger_events":["pointerdown","focusin","click","input","change","submit"]"#
    ));
    assert!(json.contains(r#""readiness_contract":"wasm_ready_before_handler_dispatch""#));
    assert!(json.contains(r#""phases":["attach_listeners","ensure_wasm_ready","dispatch_handler","apply_patch_batch","cleanup_listeners"]"#));
    assert!(json.contains(r#""dom_handle_policies":[{"#));
    assert!(json.contains(r#""handle_id":"ProductCard_root_handle""#));
    assert!(json.contains(r#""opaque":true"#));
    assert!(json.contains(r#""exported":false"#));
    assert!(json.contains(r#""patch_host_binding":"dom.apply_patch_batch""#));
    assert!(json.contains(r#""keyed_list_patches":[]"#));
}

// Test scenario: compact_runtime_adapter_is_smaller_than_audit_json.
#[test]
// Test helper: compact_runtime_adapter_is_smaller_than_audit_json.
fn compact_runtime_adapter_is_smaller_than_audit_json() {
    let plan = product_card_runtime_adapter_plan();
    let audit_json = emit_runtime_adapter_json(&plan);
    let compact_json = emit_runtime_adapter_compact_json(&plan);

    assert!(compact_json.contains(r#""v":1"#));
    assert!(compact_json.contains(r#""c":"ProductCard""#));
    assert!(compact_json.contains(r#""l":["#));
    assert!(compact_json.contains(r#""h":[["ProductCard_root_handle",17]]"#));
    assert!(compact_json.contains(r#""d":["#));
    assert!(compact_json.contains(r#""k":["#));
    assert!(compact_json.contains(r#""x":["#));
    assert_eq!(
        compact_json
            .matches(r#""r":"wasm_ready_before_handler_dispatch""#)
            .count(),
        1
    );
    assert!(
        compact_json.len() < audit_json.len(),
        "compact runtime adapter should be smaller than audit JSON"
    );
}

// Test scenario: product_list_runtime_adapter_carries_keyed_list_patch_contract_without_handlers.
#[test]
// Test helper: product_list_runtime_adapter_carries_keyed_list_patch_contract_without_handlers.
fn product_list_runtime_adapter_carries_keyed_list_patch_contract_without_handlers() {
    let plan = product_list_runtime_adapter_plan();

    assert_eq!(plan.component_name, "ProductList");
    assert!(plan.listener_bindings.is_empty());
    assert!(plan.dom_handle_policies.is_empty());
    assert!(plan.dispatch_bindings.is_empty());
    assert_eq!(plan.keyed_list_patches.len(), 1);
    assert_eq!(plan.keyed_list_patches[0].key_type, "ProductId");
    assert_eq!(
        plan.keyed_list_patches[0].patch_host_binding,
        "dom.apply_keyed_list_patch"
    );
    assert_eq!(
        plan.keyed_list_patches[0].diff_strategy,
        "stable_keyed_dom_patch"
    );
    assert_eq!(
        plan.keyed_list_patches[0].row_input_source,
        "state ProductList products: Array<Product>"
    );
    assert_eq!(plan.keyed_list_patches[0].row_input_type, "Array<Product>");
    assert_eq!(
        plan.keyed_list_patches[0].diff_ops,
        ["insert", "delete", "move", "update"]
    );

    let json = emit_runtime_adapter_json(&plan);
    let compact = emit_runtime_adapter_compact_json(&plan);
    assert!(json.contains(r#""keyed_list_patches":[{"#));
    assert!(json.contains(r#""row_input_source":"state ProductList products: Array<Product>""#));
    assert!(json.contains(r#""row_input_type":"Array<Product>""#));
    assert!(json.contains(r#""diff_ops":["insert","delete","move","update"]"#));
    assert!(compact.contains(r#""k":[["#));
    assert!(compact.contains(r#""ProductId""#));
    assert!(compact.contains(r#""dom.apply_keyed_list_patch""#));
    assert!(compact.contains(r#"["i","d","m","u"]"#));
}

// Test scenario: interactive_keyed_runtime_adapter_declares_row_input_dispatch_binding.
#[test]
// Test helper: interactive_keyed_runtime_adapter_declares_row_input_dispatch_binding.
fn interactive_keyed_runtime_adapter_declares_row_input_dispatch_binding() {
    let plan = interactive_keyed_runtime_adapter_plan();

    assert_eq!(plan.dispatch_bindings.len(), 2);
    let row_input = &plan.dispatch_bindings[1];
    assert_eq!(row_input.render_node_id, NodeId(8));
    assert_eq!(row_input.event, "click");
    assert_eq!(
        row_input.wasm_entrypoint,
        "Inventory_keyed_list_n4_runtime_descriptor"
    );
    assert_eq!(
        row_input.runtime_state_replace_entrypoint.as_deref(),
        Some("Inventory_keyed_list_n4_replace_runtime_rows")
    );
    assert_eq!(row_input.patch_host_binding, "dom.apply_keyed_list_patch");
    assert_eq!(
        row_input.payload.as_deref(),
        Some("product-42\t<article>Real Product</article>\nproduct-43\t<article>Second Product</article>")
    );

    let json = emit_runtime_adapter_json(&plan);
    let compact = emit_runtime_adapter_compact_json(&plan);
    assert!(json.contains(r#""payload":"product-42\t<article>Real Product</article>\nproduct-43\t<article>Second Product</article>""#));
    assert!(json.contains(
        r#""runtime_state_replace_entrypoint":"Inventory_keyed_list_n4_replace_runtime_rows""#
    ));
    assert!(compact.contains("Inventory_keyed_list_n4_runtime_descriptor"));
    assert!(compact.contains("Inventory_keyed_list_n4_replace_runtime_rows"));
    assert!(compact.contains("product-42\\t<article>Real Product</article>\\nproduct-43\\t<article>Second Product</article>"));
}

// Test scenario: oninput_runtime_adapter_maps_to_dom_input_event.
#[test]
// Test helper: oninput_runtime_adapter_maps_to_dom_input_event.
fn oninput_runtime_adapter_maps_to_dom_input_event() {
    let plan = input_counter_runtime_adapter_plan();

    assert_eq!(plan.component_name, "InputCounter");
    assert_eq!(plan.listener_bindings.len(), 1);
    assert_eq!(plan.listener_bindings[0].event, "input");
    assert!(plan.listener_bindings[0]
        .trigger_events
        .iter()
        .any(|event| event == "input"));
    assert_eq!(plan.dispatch_bindings.len(), 1);
    assert_eq!(plan.dispatch_bindings[0].event, "input");
    assert_eq!(
        plan.dispatch_bindings[0].patch_host_binding,
        "dom.apply_patch_batch"
    );

    let json = emit_runtime_adapter_json(&plan);
    let compact = emit_runtime_adapter_compact_json(&plan);
    assert!(json.contains(r#""event":"input""#));
    assert!(compact.contains(r#""input""#));
    assert!(compact.contains("InputCounter_onInput_"));
}

// Test helper: product_card_runtime_adapter_plan.
fn product_card_runtime_adapter_plan() -> wex_compiler::RuntimeAdapterPlan {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let component = &render.components[0];
    let mir = plan_wex_mir(component).expect("wex mir");
    let patch = plan_patch_from_wex_mir(&mir);
    let wasm = plan_wasm(component).expect("wasm");
    let wasm_loading = plan_wasm_loading_manifest(&wasm);
    let bindings = plan_bindings(component, &wasm).expect("bindings");
    plan_runtime_adapter(&bindings, &patch, &wasm_loading)
}

// Test helper: product_list_runtime_adapter_plan.
fn product_list_runtime_adapter_plan() -> wex_compiler::RuntimeAdapterPlan {
    let source = SourceFile::new(
        "ProductList.wex",
        include_str!("../../../fixtures/ProductList.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let component = &render.components[0];
    let mir = plan_wex_mir(component).expect("wex mir");
    let patch = plan_patch_from_wex_mir(&mir);
    let bindings = BindingPlan {
        component_name: component.name.clone(),
        bindings: Vec::new(),
        dom_handles: Vec::new(),
    };
    let wasm_loading = WasmLoadingManifest {
        component_name: component.name.clone(),
        wasm: "ProductList.wasm".to_string(),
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
        ],
        readiness_contract: "wasm_ready_before_handler_dispatch".to_string(),
    };
    plan_runtime_adapter(&bindings, &patch, &wasm_loading)
}

// Test helper: interactive_keyed_runtime_adapter_plan.
fn interactive_keyed_runtime_adapter_plan() -> wex_compiler::RuntimeAdapterPlan {
    let mir = interactive_keyed_list_mir();
    let patch = plan_patch_from_wex_mir(&mir);
    let bindings = BindingPlan {
        component_name: "Inventory".to_string(),
        bindings: vec![
            WebApiBindingNeed {
                name: "click.event".to_string(),
                browser_surface: "Event".to_string(),
                render_node_id: NodeId(8),
                wasm_entrypoint: "Inventory_onClick_n1".to_string(),
                ownership: "ComponentInstance".to_string(),
                cleanup_required: false,
                approved_by_architecture: true,
            },
            WebApiBindingNeed {
                name: "listener.attach".to_string(),
                browser_surface: "EventTarget".to_string(),
                render_node_id: NodeId(8),
                wasm_entrypoint: "Inventory_onClick_n1".to_string(),
                ownership: "ComponentInstance".to_string(),
                cleanup_required: false,
                approved_by_architecture: true,
            },
        ],
        dom_handles: Vec::new(),
    };
    let wasm_loading = WasmLoadingManifest {
        component_name: "Inventory".to_string(),
        wasm: "Inventory.wasm".to_string(),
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
        ],
        readiness_contract: "wasm_ready_before_handler_dispatch".to_string(),
    };
    plan_runtime_adapter(&bindings, &patch, &wasm_loading)
}

// Test helper: input_counter_runtime_adapter_plan.
fn input_counter_runtime_adapter_plan() -> wex_compiler::RuntimeAdapterPlan {
    let source = SourceFile::new(
        "InputCounter.wex",
        "page InputCounter { state count: Int = 0 view { input(onInput: event => count += 1, aria-label: \"Filter\") text(count) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let component = &render.components[0];
    let mir = plan_wex_mir(component).expect("wex mir");
    let patch = plan_patch_from_wex_mir(&mir);
    let wasm = plan_wasm(component).expect("wasm");
    let wasm_loading = plan_wasm_loading_manifest(&wasm);
    let bindings = plan_bindings(component, &wasm).expect("bindings");
    plan_runtime_adapter(&bindings, &patch, &wasm_loading)
}

// Test helper: interactive_keyed_list_mir.
fn interactive_keyed_list_mir() -> WexMirComponent {
    WexMirComponent {
        component_name: "Inventory".to_string(),
        handlers: vec![WexMirHandler {
            event_name: "onClick".to_string(),
            payload_type: "MouseEvent".to_string(),
            effect: "storage".to_string(),
            render_node_id: NodeId(8),
            state_mutation: None,
            ownership: "ComponentInstance".to_string(),
            cleanup_binding: "listener.detach".to_string(),
        }],
        keyed_lists: vec![WexMirKeyedList {
            render_node_id: NodeId(4),
            key_type: "ProductId".to_string(),
            ownership: "ComponentInstance".to_string(),
            patch_binding: "dom.apply_keyed_list_patch".to_string(),
            iterable: "products".to_string(),
            iterable_type: "Array<Product>".to_string(),
            row_input_source: "state Inventory products: Array<Product>".to_string(),
            row_input_type: "Array<Product>".to_string(),
            item_binding: "product".to_string(),
            item_type: "Product".to_string(),
            key_expr: "product.id".to_string(),
            template_html: "<article>{{product.name}}</article>".to_string(),
            snapshot_key: "product-42".to_string(),
            snapshot_html: "<article>Real Product</article>".to_string(),
            snapshot_rows: vec![
                WexMirKeyedListSnapshotRow {
                    key: "product-42".to_string(),
                    html: "<article>Real Product</article>".to_string(),
                },
                WexMirKeyedListSnapshotRow {
                    key: "product-43".to_string(),
                    html: "<article>Second Product</article>".to_string(),
                },
            ],
        }],
        blocks: vec![WexMirBasicBlock {
            id: 0,
            owner_handler: "onClick".to_string(),
            statements: vec![
                WexMirStatement::ReadEvent {
                    payload_type: "MouseEvent".to_string(),
                },
                WexMirStatement::DispatchEffect {
                    effect: "storage".to_string(),
                },
                WexMirStatement::QueuePatchBatch {
                    render_node_id: NodeId(8),
                },
            ],
            terminator: WexMirTerminator::ReturnToHost,
        }],
    }
}

use wex_compiler::{
    check_program, emit_bindings_json, lower_program_to_render_ir, parse_source, plan_bindings,
    plan_wasm, validate_binding_allowlist, BindingPlanError, SourceFile, WebApiBindingNeed,
};

// Test scenario: product_card_lists_click_bindings.
#[test]
// Test helper: product_card_lists_click_bindings.
fn product_card_lists_click_bindings() {
    let plan = product_card_binding_plan();
    let names = plan
        .bindings
        .iter()
        .map(|binding| binding.name.as_str())
        .collect::<Vec<_>>();

    assert!(names.contains(&"click.event"));
    assert!(names.contains(&"listener.attach"));
    assert!(names.contains(&"listener.detach"));
    assert!(names.contains(&"dom.handle"));
    assert!(names.contains(&"dom.apply_patch_batch"));
    assert!(names.contains(&"component.unmount"));
}

// Test scenario: input_counter_lists_input_event_binding.
#[test]
// Test helper: input_counter_lists_input_event_binding.
fn input_counter_lists_input_event_binding() {
    let plan = input_counter_binding_plan();
    let input = plan
        .bindings
        .iter()
        .find(|binding| binding.name == "input.event")
        .expect("input event binding");

    assert_eq!(input.browser_surface, "Event");
    assert!(input.wasm_entrypoint.starts_with("InputCounter_onInput_"));
    assert!(plan
        .bindings
        .iter()
        .any(|binding| binding.name == "listener.attach"));
}

// Test scenario: every_binding_references_node_entrypoint_and_ownership.
#[test]
// Test helper: every_binding_references_node_entrypoint_and_ownership.
fn every_binding_references_node_entrypoint_and_ownership() {
    let plan = product_card_binding_plan();

    assert!(plan
        .bindings
        .iter()
        .all(|binding| binding.render_node_id.0 > 0));
    assert!(plan
        .bindings
        .iter()
        .all(|binding| binding.ownership == "ComponentInstance"));
    assert!(plan
        .bindings
        .iter()
        .all(|binding| binding.approved_by_architecture));
}

// Test scenario: binding_outside_allowlist_is_rejected.
#[test]
// Test helper: binding_outside_allowlist_is_rejected.
fn binding_outside_allowlist_is_rejected() {
    let err = validate_binding_allowlist(&[WebApiBindingNeed {
        name: "window.eval".to_string(),
        browser_surface: "window".to_string(),
        render_node_id: wex_compiler::NodeId(1),
        wasm_entrypoint: "Bad_onClick_n1".to_string(),
        ownership: "ComponentInstance".to_string(),
        cleanup_required: false,
        approved_by_architecture: false,
    }])
    .expect_err("unknown binding must fail");

    assert_eq!(
        err,
        BindingPlanError {
            message: "Binding `window.eval` is not allowlisted.".to_string()
        }
    );
}

// Test scenario: listener_detach_declares_cleanup.
#[test]
// Test helper: listener_detach_declares_cleanup.
fn listener_detach_declares_cleanup() {
    let plan = product_card_binding_plan();
    let detach = plan
        .bindings
        .iter()
        .find(|binding| binding.name == "listener.detach")
        .expect("detach binding");

    assert!(detach.cleanup_required);
    assert_eq!(detach.ownership, "ComponentInstance");
}

// Test scenario: component_unmount_declares_cleanup.
#[test]
// Test helper: component_unmount_declares_cleanup.
fn component_unmount_declares_cleanup() {
    let plan = product_card_binding_plan();
    let unmount = plan
        .bindings
        .iter()
        .find(|binding| binding.name == "component.unmount")
        .expect("unmount binding");

    assert!(unmount.cleanup_required);
    assert_eq!(unmount.browser_surface, "Lifecycle");
    assert_eq!(unmount.ownership, "ComponentInstance");
}

// Test scenario: dom_handle_references_component_root.
#[test]
// Test helper: dom_handle_references_component_root.
fn dom_handle_references_component_root() {
    let plan = product_card_binding_plan();
    let handle = plan
        .bindings
        .iter()
        .find(|binding| binding.name == "dom.handle")
        .expect("dom handle binding");

    assert_eq!(handle.browser_surface, "Element");
    assert_eq!(handle.render_node_id.0, 17);
    assert_eq!(handle.wasm_entrypoint, "ProductCard_mount");
}

// Test scenario: opaque_dom_handle_policy_is_component_owned_and_non_exported.
#[test]
// Test helper: opaque_dom_handle_policy_is_component_owned_and_non_exported.
fn opaque_dom_handle_policy_is_component_owned_and_non_exported() {
    let plan = product_card_binding_plan();

    assert_eq!(plan.dom_handles.len(), 1);
    let handle = &plan.dom_handles[0];
    assert_eq!(handle.handle_id, "ProductCard_root_handle");
    assert_eq!(handle.render_node_id.0, 17);
    assert_eq!(handle.browser_surface, "Element");
    assert_eq!(handle.owner, "ComponentInstance");
    assert_eq!(handle.lifetime, "component");
    assert!(handle.opaque);
    assert!(!handle.exported);
    assert_eq!(handle.cleanup_binding, "component.unmount");
}

// Test scenario: bindings_json_emits_opaque_dom_handle_policy.
#[test]
// Test helper: bindings_json_emits_opaque_dom_handle_policy.
fn bindings_json_emits_opaque_dom_handle_policy() {
    let json = emit_bindings_json(&product_card_binding_plan());

    assert!(json.contains(r#""dom_handles":["#));
    assert!(json.contains(r#""handle_id":"ProductCard_root_handle""#));
    assert!(json.contains(r#""owner":"ComponentInstance""#));
    assert!(json.contains(r#""lifetime":"component""#));
    assert!(json.contains(r#""opaque":true"#));
    assert!(json.contains(r#""exported":false"#));
    assert!(json.contains(r#""cleanup_binding":"component.unmount""#));
}

// Test helper: product_card_binding_plan.
fn product_card_binding_plan() -> wex_compiler::BindingPlan {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let wasm = plan_wasm(&render.components[0]).expect("wasm plan");
    plan_bindings(&render.components[0], &wasm).expect("binding plan")
}

// Test helper: input_counter_binding_plan.
fn input_counter_binding_plan() -> wex_compiler::BindingPlan {
    let source = SourceFile::new(
        "InputCounter.wex",
        "page InputCounter { state count: Int = 0 view { input(onInput: event => count += 1, aria-label: \"Filter\") text(count) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let wasm = plan_wasm(&render.components[0]).expect("wasm plan");
    plan_bindings(&render.components[0], &wasm).expect("binding plan")
}

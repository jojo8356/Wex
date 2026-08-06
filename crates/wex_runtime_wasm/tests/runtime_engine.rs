use wex_runtime_wasm::{
    validate_plan, RuntimeAdapterPlan, RuntimeCleanupBinding, RuntimeDispatchBinding,
    RuntimeDomHandlePolicy, RuntimeEngine, RuntimeError, RuntimeEvent, RuntimeListenerBinding,
};

// Test scenario: runtime_mounts_lazy_wasm_plan_without_js_core.
#[test]
// Test helper: runtime_mounts_lazy_wasm_plan_without_js_core.
fn runtime_mounts_lazy_wasm_plan_without_js_core() {
    let engine = RuntimeEngine::mount(product_card_plan()).expect("mount runtime");

    assert_eq!(engine.state().component_name, "ProductCard");
    assert_eq!(engine.state().listeners_attached, 1);
    assert!(!engine.state().wasm_ready);
    assert_eq!(engine.state().dispatched_handlers, 0);
    assert_eq!(engine.memory_stats().dom_handles, 1);
    assert_eq!(engine.memory_stats().listeners, 1);
    assert_eq!(engine.memory_stats().patch_buffers, 0);
    assert!(!engine.memory_stats().retained_after_unmount);
}

// Test scenario: runtime_ensures_wasm_ready_before_dispatch_and_patch_batch.
#[test]
// Test helper: runtime_ensures_wasm_ready_before_dispatch_and_patch_batch.
fn runtime_ensures_wasm_ready_before_dispatch_and_patch_batch() {
    let mut engine = RuntimeEngine::mount(product_card_plan()).expect("mount runtime");

    engine
        .dispatch(RuntimeEvent {
            render_node_id: 8,
            event: "click",
        })
        .expect("dispatch click");

    assert!(engine.state().wasm_ready);
    assert_eq!(engine.state().dispatched_handlers, 1);
    assert_eq!(engine.state().patch_batches_applied, 1);
    assert_eq!(engine.memory_stats().patch_buffers, 0);
    assert_eq!(engine.memory_stats().dom_handles, 1);
    assert_eq!(engine.memory_stats().listeners, 1);
}

// Test scenario: runtime_unmount_runs_cleanup_bindings_and_detaches_listeners.
#[test]
// Test helper: runtime_unmount_runs_cleanup_bindings_and_detaches_listeners.
fn runtime_unmount_runs_cleanup_bindings_and_detaches_listeners() {
    let mut engine = RuntimeEngine::mount(product_card_plan()).expect("mount runtime");

    engine.unmount();

    assert_eq!(engine.state().listeners_attached, 0);
    assert_eq!(engine.state().cleanup_bindings_ran, 2);
    assert_eq!(engine.memory_stats().dom_handles, 0);
    assert_eq!(engine.memory_stats().listeners, 0);
    assert_eq!(engine.memory_stats().patch_buffers, 0);
    assert!(!engine.memory_stats().retained_after_unmount);
}

// Test scenario: runtime_rejects_plan_that_requires_core_js.
#[test]
// Test helper: runtime_rejects_plan_that_requires_core_js.
fn runtime_rejects_plan_that_requires_core_js() {
    let mut plan = product_card_plan();
    plan.core_js_required = true;

    let err = validate_plan(&plan).expect_err("core JS must be rejected");

    assert_eq!(err, RuntimeError::CoreJsRequired);
}

// Test scenario: runtime_rejects_dispatch_without_listener_binding.
#[test]
// Test helper: runtime_rejects_dispatch_without_listener_binding.
fn runtime_rejects_dispatch_without_listener_binding() {
    let mut engine = RuntimeEngine::mount(product_card_plan()).expect("mount runtime");

    let err = engine
        .dispatch(RuntimeEvent {
            render_node_id: 99,
            event: "click",
        })
        .expect_err("missing listener must fail");

    assert_eq!(
        err,
        RuntimeError::ListenerMissing {
            render_node_id: 99,
            event: "click".to_string()
        }
    );
}

// Test scenario: runtime_rejects_listener_without_detach_cleanup.
#[test]
// Test helper: runtime_rejects_listener_without_detach_cleanup.
fn runtime_rejects_listener_without_detach_cleanup() {
    let mut plan = product_card_plan();
    plan.cleanup_bindings = &[RuntimeCleanupBinding {
        render_node_id: 17,
        binding: "component.unmount",
    }];

    let err = validate_plan(&plan).expect_err("listener cleanup must be required");

    assert_eq!(
        err,
        RuntimeError::MissingCleanupBinding {
            render_node_id: 8,
            binding: "listener.detach".to_string()
        }
    );
}

// Test scenario: runtime_rejects_interactive_component_without_unmount_cleanup.
#[test]
// Test helper: runtime_rejects_interactive_component_without_unmount_cleanup.
fn runtime_rejects_interactive_component_without_unmount_cleanup() {
    let mut plan = product_card_plan();
    plan.cleanup_bindings = &[RuntimeCleanupBinding {
        render_node_id: 8,
        binding: "listener.detach",
    }];

    let err = validate_plan(&plan).expect_err("component cleanup must be required");

    assert_eq!(
        err,
        RuntimeError::MissingCleanupBinding {
            render_node_id: 0,
            binding: "component.unmount".to_string()
        }
    );
}

// Test scenario: runtime_rejects_interactive_component_without_dom_handle_policy.
#[test]
// Test helper: runtime_rejects_interactive_component_without_dom_handle_policy.
fn runtime_rejects_interactive_component_without_dom_handle_policy() {
    let mut plan = product_card_plan();
    plan.dom_handle_policies = &[];

    let err = validate_plan(&plan).expect_err("DOM handle policy must be required");

    assert_eq!(
        err,
        RuntimeError::InvalidDomHandlePolicy {
            handle_id: "component-root".to_string(),
            reason: "interactive component must declare at least one DOM handle policy".to_string()
        }
    );
}

// Test scenario: runtime_rejects_non_opaque_dom_handle_policy.
#[test]
// Test helper: runtime_rejects_non_opaque_dom_handle_policy.
fn runtime_rejects_non_opaque_dom_handle_policy() {
    let mut plan = product_card_plan();
    let policies = [RuntimeDomHandlePolicy {
        opaque: false,
        ..root_dom_handle_policy()
    }];
    plan.dom_handle_policies = &policies;

    let err = validate_plan(&plan).expect_err("DOM handle must be opaque");

    assert_eq!(
        err,
        RuntimeError::InvalidDomHandlePolicy {
            handle_id: "ProductCard_root_handle".to_string(),
            reason: "handle must be opaque".to_string()
        }
    );
}

// Test scenario: runtime_rejects_exported_dom_handle_policy.
#[test]
// Test helper: runtime_rejects_exported_dom_handle_policy.
fn runtime_rejects_exported_dom_handle_policy() {
    let mut plan = product_card_plan();
    let policies = [RuntimeDomHandlePolicy {
        exported: true,
        ..root_dom_handle_policy()
    }];
    plan.dom_handle_policies = &policies;

    let err = validate_plan(&plan).expect_err("DOM handle must not be exported");

    assert_eq!(
        err,
        RuntimeError::InvalidDomHandlePolicy {
            handle_id: "ProductCard_root_handle".to_string(),
            reason: "handle must not be exported".to_string()
        }
    );
}

// Test scenario: runtime_rejects_dom_handle_policy_without_matching_cleanup.
#[test]
// Test helper: runtime_rejects_dom_handle_policy_without_matching_cleanup.
fn runtime_rejects_dom_handle_policy_without_matching_cleanup() {
    let mut plan = product_card_plan();
    let policies = [RuntimeDomHandlePolicy {
        cleanup_binding: "listener.detach",
        ..root_dom_handle_policy()
    }];
    plan.dom_handle_policies = &policies;

    let err = validate_plan(&plan).expect_err("DOM handle cleanup must match");

    assert_eq!(
        err,
        RuntimeError::InvalidDomHandlePolicy {
            handle_id: "ProductCard_root_handle".to_string(),
            reason: "cleanup binding must release the handle render node".to_string()
        }
    );
}

// Test helper: product_card_plan.
fn product_card_plan() -> RuntimeAdapterPlan<'static> {
    RuntimeAdapterPlan {
        component_name: "ProductCard",
        core_js_required: false,
        wasm_loading: "defer_until_interactive",
        trigger_events: &["pointerdown", "focusin", "click"],
        readiness_contract: "wasm_ready_before_handler_dispatch",
        dom_handle_policies: &[PRODUCT_CARD_ROOT_DOM_HANDLE],
        listener_bindings: &[RuntimeListenerBinding {
            render_node_id: 8,
            event: "click",
            wasm_entrypoint: "ProductCard_onClick_n1",
        }],
        dispatch_bindings: &[RuntimeDispatchBinding {
            render_node_id: 8,
            event: "click",
            wasm_entrypoint: "ProductCard_onClick_n1",
            patch_host_binding: "dom.apply_patch_batch",
        }],
        keyed_list_patch_bindings: &[],
        cleanup_bindings: &[
            RuntimeCleanupBinding {
                render_node_id: 17,
                binding: "component.unmount",
            },
            RuntimeCleanupBinding {
                render_node_id: 8,
                binding: "listener.detach",
            },
        ],
    }
}

// Test fixture: PRODUCT_CARD_ROOT_DOM_HANDLE.
const PRODUCT_CARD_ROOT_DOM_HANDLE: RuntimeDomHandlePolicy<'static> = RuntimeDomHandlePolicy {
    handle_id: "ProductCard_root_handle",
    render_node_id: 17,
    browser_surface: "Element",
    owner: "ComponentInstance",
    lifetime: "component",
    opaque: true,
    exported: false,
    cleanup_binding: "component.unmount",
};

// Test helper: root_dom_handle_policy.
fn root_dom_handle_policy() -> RuntimeDomHandlePolicy<'static> {
    PRODUCT_CARD_ROOT_DOM_HANDLE
}

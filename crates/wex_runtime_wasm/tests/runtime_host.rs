use wex_runtime_wasm::{
    RuntimeAdapterPlan, RuntimeCleanupBinding, RuntimeDispatchBinding, RuntimeDomHandlePolicy,
    RuntimeEngine, RuntimeError, RuntimeEvent, RuntimeHost, RuntimeKeyedListPatchBinding,
    RuntimeListenerBinding,
};

#[derive(Default)]
// Test double recording browser host operations.
struct FakeHost {
    ops: Vec<String>,
}

// Implements the runtime host boundary as an operation log.
impl RuntimeHost for FakeHost {
    // Records listener attachment calls.
    fn attach_listener(&mut self, render_node_id: u32, event: &str) {
        self.ops.push(format!("attach:{render_node_id}:{event}"));
    }

    // Records Wasm readiness checks.
    fn ensure_wasm_ready(&mut self, wasm_entrypoint: &str) {
        self.ops
            .push(format!("ensure_wasm_ready:{wasm_entrypoint}"));
    }

    // Records handler dispatch calls.
    fn dispatch_handler(&mut self, wasm_entrypoint: &str) {
        self.ops.push(format!("dispatch_handler:{wasm_entrypoint}"));
    }

    // Records normal patch batch application.
    fn apply_patch_batch(&mut self, host_binding: &str) {
        self.ops.push(format!("apply_patch_batch:{host_binding}"));
    }

    // Records compact keyed-list patch application.
    fn apply_keyed_list_patch(&mut self, render_node_id: u32, key_type: &str, payload: &str) {
        self.ops.push(format!(
            "apply_keyed_list_patch:{render_node_id}:{key_type}:{payload}"
        ));
    }

    // Records listener detachment calls.
    fn detach_listener(&mut self, render_node_id: u32, event: &str) {
        self.ops.push(format!("detach:{render_node_id}:{event}"));
    }

    // Records component unmount calls.
    fn unmount_component(&mut self, render_node_id: u32) {
        self.ops.push(format!("unmount_component:{render_node_id}"));
    }
}

// Test scenario: host_runtime_mount_dispatch_unmount_uses_web_api_boundary_order.
#[test]
// Test helper: host_runtime_mount_dispatch_unmount_uses_web_api_boundary_order.
fn host_runtime_mount_dispatch_unmount_uses_web_api_boundary_order() {
    let mut host = FakeHost::default();
    let mut engine =
        RuntimeEngine::mount_with_host(product_card_plan(), &mut host).expect("mount with host");

    assert_eq!(host.ops, ["attach:8:click"]);
    assert_eq!(engine.state().listeners_attached, 1);
    assert!(!engine.state().wasm_ready);
    assert_eq!(engine.memory_stats().dom_handles, 1);
    assert_eq!(engine.memory_stats().listeners, 1);

    engine
        .dispatch_with_host(
            RuntimeEvent {
                render_node_id: 8,
                event: "click",
            },
            &mut host,
        )
        .expect("dispatch with host");

    assert_eq!(
        host.ops,
        [
            "attach:8:click",
            "ensure_wasm_ready:ProductCard_onClick_n1",
            "dispatch_handler:ProductCard_onClick_n1",
            "apply_patch_batch:dom.apply_patch_batch"
        ]
    );
    assert!(engine.state().wasm_ready);
    assert_eq!(engine.state().dispatched_handlers, 1);
    assert_eq!(engine.state().patch_batches_applied, 1);
    assert_eq!(engine.memory_stats().patch_buffers, 0);
    assert_eq!(engine.memory_stats().dom_handles, 1);
    assert_eq!(engine.memory_stats().listeners, 1);

    engine.unmount_with_host(&mut host);

    assert_eq!(
        host.ops,
        [
            "attach:8:click",
            "ensure_wasm_ready:ProductCard_onClick_n1",
            "dispatch_handler:ProductCard_onClick_n1",
            "apply_patch_batch:dom.apply_patch_batch",
            "unmount_component:17",
            "detach:8:click"
        ]
    );
    assert_eq!(engine.state().listeners_attached, 0);
    assert_eq!(engine.state().cleanup_bindings_ran, 2);
    assert_eq!(engine.memory_stats().dom_handles, 0);
    assert_eq!(engine.memory_stats().listeners, 0);
    assert_eq!(engine.memory_stats().patch_buffers, 0);
    assert!(!engine.memory_stats().retained_after_unmount);
}

// Test scenario: host_runtime_dispatches_keyed_list_payload_after_handler.
#[test]
// Test helper: host_runtime_dispatches_keyed_list_payload_after_handler.
fn host_runtime_dispatches_keyed_list_payload_after_handler() {
    let mut host = FakeHost::default();
    let mut engine =
        RuntimeEngine::mount_with_host(inventory_plan(), &mut host).expect("mount with host");
    host.ops.clear();

    engine
        .dispatch_keyed_list_patch_with_host(
            RuntimeEvent {
                render_node_id: 8,
                event: "click",
            },
            4,
            "ProductId",
            r#"[["i","a",0,"<article>A</article>"]]"#,
            &mut host,
        )
        .expect("dispatch keyed list payload");

    assert_eq!(
        host.ops,
        [
            "ensure_wasm_ready:Inventory_onClick_n1",
            "dispatch_handler:Inventory_onClick_n1",
            r#"apply_keyed_list_patch:4:ProductId:[["i","a",0,"<article>A</article>"]]"#,
        ]
    );
    assert!(engine.state().wasm_ready);
    assert_eq!(engine.state().dispatched_handlers, 1);
    assert_eq!(engine.state().patch_batches_applied, 1);
    assert_eq!(engine.memory_stats().patch_buffers, 0);
}

// Test scenario: host_runtime_rejects_unknown_keyed_list_before_host_calls.
#[test]
// Test helper: host_runtime_rejects_unknown_keyed_list_before_host_calls.
fn host_runtime_rejects_unknown_keyed_list_before_host_calls() {
    let mut host = FakeHost::default();
    let mut engine =
        RuntimeEngine::mount_with_host(inventory_plan(), &mut host).expect("mount with host");
    host.ops.clear();

    let err = engine
        .dispatch_keyed_list_patch_with_host(
            RuntimeEvent {
                render_node_id: 8,
                event: "click",
            },
            99,
            "ProductId",
            r#"[["d","a"]]"#,
            &mut host,
        )
        .expect_err("unknown keyed list must fail");

    assert_eq!(
        err,
        RuntimeError::KeyedListPatchMissing {
            render_node_id: 99,
            key_type: "ProductId".to_string()
        }
    );
    assert!(host.ops.is_empty());
    assert!(!engine.state().wasm_ready);
    assert_eq!(engine.state().dispatched_handlers, 0);
    assert_eq!(engine.state().patch_batches_applied, 0);
}

// Test scenario: host_runtime_rejects_missing_dispatch_binding_before_dispatch_host_calls.
#[test]
// Test helper: host_runtime_rejects_missing_dispatch_binding_before_dispatch_host_calls.
fn host_runtime_rejects_missing_dispatch_binding_before_dispatch_host_calls() {
    let mut plan = product_card_plan();
    plan.dispatch_bindings = &[];
    let mut host = FakeHost::default();
    let mut engine = RuntimeEngine::mount_with_host(plan, &mut host).expect("mount with host");
    host.ops.clear();

    let err = engine
        .dispatch_with_host(
            RuntimeEvent {
                render_node_id: 8,
                event: "click",
            },
            &mut host,
        )
        .expect_err("dispatch binding must be required");

    assert_eq!(
        err,
        RuntimeError::DispatchMissing {
            render_node_id: 8,
            event: "click".to_string()
        }
    );
    assert!(host.ops.is_empty());
    assert!(!engine.state().wasm_ready);
    assert_eq!(engine.state().dispatched_handlers, 0);
    assert_eq!(engine.state().patch_batches_applied, 0);
}

// Test scenario: host_runtime_rejects_core_js_before_attaching_host_listeners.
#[test]
// Test helper: host_runtime_rejects_core_js_before_attaching_host_listeners.
fn host_runtime_rejects_core_js_before_attaching_host_listeners() {
    let mut plan = product_card_plan();
    plan.core_js_required = true;
    let mut host = FakeHost::default();

    let err =
        RuntimeEngine::mount_with_host(plan, &mut host).expect_err("core JS must be rejected");

    assert_eq!(err, RuntimeError::CoreJsRequired);
    assert!(host.ops.is_empty());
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

// Test helper: inventory_plan.
fn inventory_plan() -> RuntimeAdapterPlan<'static> {
    RuntimeAdapterPlan {
        component_name: "Inventory",
        core_js_required: false,
        wasm_loading: "defer_until_interactive",
        trigger_events: &["pointerdown", "focusin", "click"],
        readiness_contract: "wasm_ready_before_handler_dispatch",
        dom_handle_policies: &[INVENTORY_ROOT_DOM_HANDLE],
        listener_bindings: &[RuntimeListenerBinding {
            render_node_id: 8,
            event: "click",
            wasm_entrypoint: "Inventory_onClick_n1",
        }],
        dispatch_bindings: &[RuntimeDispatchBinding {
            render_node_id: 8,
            event: "click",
            wasm_entrypoint: "Inventory_onClick_n1",
            patch_host_binding: "dom.apply_patch_batch",
        }],
        keyed_list_patch_bindings: &[RuntimeKeyedListPatchBinding {
            render_node_id: 4,
            key_type: "ProductId",
            wasm_entrypoint: "Inventory_onClick_n1",
            patch_host_binding: "dom.apply_keyed_list_patch",
        }],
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

// Test fixture: INVENTORY_ROOT_DOM_HANDLE.
const INVENTORY_ROOT_DOM_HANDLE: RuntimeDomHandlePolicy<'static> = RuntimeDomHandlePolicy {
    handle_id: "Inventory_root_handle",
    render_node_id: 17,
    browser_surface: "Element",
    owner: "ComponentInstance",
    lifetime: "component",
    opaque: true,
    exported: false,
    cleanup_binding: "component.unmount",
};

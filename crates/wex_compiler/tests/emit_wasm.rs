use std::{fs, process::Command, time::SystemTime};

use wex_compiler::{
    build_wasm_plan, check_program, emit_wasm_plan_json, lower_program_to_render_ir, parse_source,
    plan_wasm, plan_wasm_from_wex_mir, NodeId, SourceFile, WasmBuildError, WasmPlan,
    WexMirBasicBlock, WexMirComponent, WexMirHandler, WexMirKeyedList, WexMirKeyedListSnapshotRow,
    WexMirStatement, WexMirTerminator,
};

// Test scenario: product_card_generates_wasm_plan_with_stable_handler.
#[test]
// Test helper: product_card_generates_wasm_plan_with_stable_handler.
fn product_card_generates_wasm_plan_with_stable_handler() {
    let plan = product_card_wasm_plan();

    assert_eq!(plan.component_name, "ProductCard");
    assert_eq!(plan.handlers.len(), 1);
    let handler = &plan.handlers[0];
    assert_eq!(handler.event_name, "onClick");
    assert_eq!(handler.effect, "storage");
    assert!(handler.entrypoint.starts_with("ProductCard_onClick_"));
    assert!(plan.lib_rs.contains("#[no_mangle]"));
    assert!(plan.lib_rs.contains(&format!("fn {}", handler.entrypoint)));
    assert!(plan.cargo_toml.contains(r#"opt-level = "z""#));
    assert!(plan.cargo_toml.contains("lto = true"));
    assert!(plan.cargo_toml.contains("codegen-units = 1"));
    assert!(plan.cargo_toml.contains(r#"panic = "abort""#));
    assert!(plan.cargo_toml.contains("strip = true"));
    assert!(plan.cargo_toml.contains("[workspace]"));
    assert!(plan.keyed_lists.is_empty());
    assert!(!plan.cargo_toml.contains("wex_runtime_wasm"));
    assert!(!plan.lib_rs.contains("diff_keyed_list"));
    assert!(!plan.lib_rs.contains("KeyedListSnapshot"));
    assert!(!plan.lib_rs.contains("KeyedListPatchTransport"));
    assert!(!plan.lib_rs.contains("KeyedListState"));
    assert!(!plan.lib_rs.contains("ComponentRuntimeState"));
    assert!(!plan.lib_rs.contains("OwnedKeyedListState"));
    assert!(!plan.lib_rs.contains("WEX_KEYED_LIST_DESCRIPTOR"));
    assert!(!plan.lib_rs.contains("descriptor_from_payload"));
    assert!(!plan.lib_rs.contains("dispatch_with_state"));
    assert!(!plan.lib_rs.contains("dispatch_to_host"));
}

// Test scenario: state_assignment_handler_generates_rust_state_cell_and_return_value.
#[test]
// Test helper: state_assignment_handler_generates_rust_state_cell_and_return_value.
fn state_assignment_handler_generates_rust_state_cell_and_return_value() {
    let plan = click_counter_wasm_plan();
    let handler = &plan.handlers[0];

    assert_eq!(handler.effect, "state");
    assert_eq!(handler.state_mutation.as_deref(), Some("count"));
    assert!(plan.lib_rs.contains("RuntimeEffect::State"));
    assert!(plan.lib_rs.contains("static WEX_STATE_COUNT"));
    assert!(plan.lib_rs.contains("fetch_add(1"));
    assert!(plan.lib_rs.contains(&format!(
        "pub extern \"C\" fn {}() -> i32",
        handler.entrypoint
    )));

    let out_dir = workspace_target_temp_dir("wex-state-counter-runtime");
    fs::create_dir_all(&out_dir).expect("create output dir");
    build_wasm_plan(&plan, &out_dir).expect("generated state runtime builds");
}

// Test scenario: oninput_generates_input_named_wasm_handler.
#[test]
// Test helper: oninput_generates_input_named_wasm_handler.
fn oninput_generates_input_named_wasm_handler() {
    let plan = input_counter_wasm_plan();
    let handler = &plan.handlers[0];

    assert_eq!(handler.event_name, "onInput");
    assert_eq!(handler.effect, "state");
    assert_eq!(handler.state_mutation.as_deref(), Some("count"));
    assert!(handler.entrypoint.starts_with("InputCounter_onInput_"));
    assert!(plan.lib_rs.contains(&format!(
        "pub extern \"C\" fn {}() -> i32",
        handler.entrypoint
    )));
    assert!(plan.lib_rs.contains(r#"event_name: "onInput""#));
}

// Test scenario: generated_rust_does_not_store_executable_handler_string.
#[test]
// Test helper: generated_rust_does_not_store_executable_handler_string.
fn generated_rust_does_not_store_executable_handler_string() {
    let plan = product_card_wasm_plan();

    assert!(!plan.lib_rs.contains("cart.add"));
    assert!(plan.lib_rs.contains("RuntimeEffect::Storage"));
    assert!(plan.lib_rs.contains("HandlerSpec"));
}

// Test scenario: wasm_plan_json_is_machine_readable_without_generated_source_dump.
#[test]
// Test helper: wasm_plan_json_is_machine_readable_without_generated_source_dump.
fn wasm_plan_json_is_machine_readable_without_generated_source_dump() {
    let plan = product_card_wasm_plan();
    let json = emit_wasm_plan_json(&plan);

    assert!(json.contains(r#""component_name":"ProductCard""#));
    assert!(json.contains(r#""crate_name":"productcard_runtime""#));
    assert!(json.contains(r#""event_name":"onClick""#));
    assert!(json.contains(r#""effect":"storage""#));
    assert!(json.contains(r#""keyed_lists":[]"#));
    assert!(json.contains(r#""lib_rs_bytes":"#));
    assert!(!json.contains("#[no_mangle]"));
    assert!(!json.contains("pub extern"));
}

// Test scenario: generated_rust_bridges_keyed_lists_to_runtime_diff_payloads.
#[test]
// Test helper: generated_rust_bridges_keyed_lists_to_runtime_diff_payloads.
fn generated_rust_bridges_keyed_lists_to_runtime_diff_payloads() {
    let plan = plan_wasm_from_wex_mir(&interactive_keyed_list_mir()).expect("wasm plan");

    assert_eq!(plan.keyed_lists.len(), 1);
    assert_eq!(plan.keyed_lists[0].render_node_id, 4);
    assert_eq!(plan.keyed_lists[0].key_type, "ProductId");
    assert_eq!(plan.keyed_lists[0].iterable, "products");
    assert_eq!(plan.keyed_lists[0].iterable_type, "Array<Product>");
    assert_eq!(
        plan.keyed_lists[0].state_source,
        "state Inventory products: Array<Product>"
    );
    assert_eq!(plan.keyed_lists[0].state_type, "Array<Product>");
    assert_eq!(plan.keyed_lists[0].item_binding, "product");
    assert_eq!(plan.keyed_lists[0].item_type, "Product");
    assert_eq!(plan.keyed_lists[0].key_expr, "product.id");
    assert_eq!(
        plan.keyed_lists[0].template_html,
        "<article>{{product.name}}</article>"
    );
    assert_eq!(plan.keyed_lists[0].snapshot_key, "product-42");
    assert_eq!(
        plan.keyed_lists[0].snapshot_html,
        "<article>Real Product</article>"
    );
    assert_eq!(plan.keyed_lists[0].snapshot_rows.len(), 2);
    assert_eq!(plan.keyed_lists[0].snapshot_rows[1].key, "product-43");
    assert_eq!(
        plan.keyed_lists[0].snapshot_rows[1].html,
        "<article>Second Product</article>"
    );
    assert_eq!(
        plan.keyed_lists[0].diff_entrypoint,
        "Inventory_keyed_list_n4_compact_payload"
    );
    assert_eq!(
        plan.keyed_lists[0].transport_entrypoint,
        "Inventory_keyed_list_n4_transport_from_snapshots"
    );
    assert_eq!(
        plan.keyed_lists[0].handler_state_entrypoints,
        ["Inventory_onClick_n1_keyed_list_n4_dispatch_with_state"]
    );
    assert_eq!(
        plan.keyed_lists[0].host_dispatch_entrypoints,
        ["Inventory_onClick_n1_keyed_list_n4_dispatch_to_host"]
    );
    assert_eq!(
        plan.keyed_lists[0].descriptor_entrypoints,
        ["Inventory_onClick_n1_keyed_list_n4_descriptor_from_payload"]
    );
    assert_eq!(
        plan.keyed_lists[0].no_arg_descriptor_entrypoints,
        ["Inventory_onClick_n1_keyed_list_n4_descriptor"]
    );
    assert!(plan.cargo_toml.contains("wex_runtime_wasm"));
    assert!(plan.lib_rs.contains("diff_keyed_list(old, new)?"));
    assert!(plan
        .lib_rs
        .contains("keyed_list_patch_payload_compact_json(&ops)"));
    assert!(plan
        .lib_rs
        .contains("Inventory_keyed_list_n4_compact_payload"));
    assert!(plan
        .lib_rs
        .contains("Inventory_keyed_list_n4_transport_from_snapshots"));
    assert!(plan.lib_rs.contains("pub struct KeyedListSnapshot"));
    assert!(plan.lib_rs.contains("pub struct KeyedListState"));
    assert!(plan.lib_rs.contains("pub struct OwnedKeyedListItem"));
    assert!(plan.lib_rs.contains("pub struct OwnedKeyedListState"));
    assert!(plan.lib_rs.contains("pub struct KeyedListPatchTransport"));
    assert!(plan
        .lib_rs
        .contains("compact_payload: Inventory_keyed_list_n4_compact_payload(old.rows, new.rows)?"));
    assert!(plan
        .lib_rs
        .contains("Inventory_onClick_n1_keyed_list_n4_dispatch_with_state"));
    assert!(plan.lib_rs.contains("state.current = next;"));
    assert!(plan
        .lib_rs
        .contains("Inventory_onClick_n1_keyed_list_n4_dispatch_to_host"));
    assert!(plan
        .lib_rs
        .contains("runtime.dispatch_keyed_list_patch_with_host"));
    assert!(plan.lib_rs.contains("RuntimeEvent {"));
    assert!(plan.lib_rs.contains("render_node_id: 8"));
    assert!(plan.lib_rs.contains(r#"event: "click""#));
    assert!(plan.lib_rs.contains("render_node_id: 4"));
    assert!(plan.lib_rs.contains(r#"key_type: "ProductId""#));
    assert!(plan.lib_rs.contains("WEX_KEYED_LIST_DESCRIPTOR"));
    assert!(plan.lib_rs.contains("WEX_KEYED_LIST_PAYLOAD"));
    assert!(plan.lib_rs.contains("parse_drag_drop_keyed_list_payload"));
    assert!(plan
        .lib_rs
        .contains("drag_drop_keyed_list_descriptor_for_state"));
    assert!(plan
        .lib_rs
        .contains("Inventory_drag_drop_keyed_list_descriptor"));
    assert!(plan
        .lib_rs
        .contains("Inventory_onClick_n1_keyed_list_n4_descriptor_from_payload"));
    assert!(plan
        .lib_rs
        .contains("Inventory_onClick_n1_keyed_list_n4_descriptor"));
    assert!(plan
        .lib_rs
        .contains("write_keyed_list_descriptor(4, 0, payload).unwrap_or(0)"));
    assert!(plan
        .lib_rs
        .contains("let old: [KeyedListItem<'static>; 0] = []"));
    assert!(plan
        .lib_rs
        .contains("html_template: \"<article>Real Product</article>\""));
    assert!(plan.lib_rs.contains("iterable: \"products\""));
    assert!(plan
        .lib_rs
        .contains("state_source: \"state Inventory products: Array<Product>\""));
    assert!(plan.lib_rs.contains("state_type: \"Array<Product>\""));
    assert!(plan.lib_rs.contains("item_binding: \"product\""));
    assert!(plan.lib_rs.contains("item_type: \"Product\""));
    assert!(plan.lib_rs.contains("key_expr: \"product.id\""));
    assert!(plan
        .lib_rs
        .contains("template_html: \"<article>{{product.name}}</article>\""));
    assert!(plan.lib_rs.contains("snapshot_key: \"product-42\""));
    assert!(plan
        .lib_rs
        .contains("snapshot_html: \"<article>Real Product</article>\""));
    assert!(plan.lib_rs.contains("pub struct ComponentDataState"));
    assert!(plan.lib_rs.contains("pub struct ComponentRuntimeState"));
    assert!(plan.lib_rs.contains("pub fn keyed_list_n4_runtime_rows"));
    assert!(plan
        .lib_rs
        .contains("pub fn replace_keyed_list_n4_runtime_rows"));
    assert!(plan
        .lib_rs
        .contains("pub fn replace_keyed_list_n4_runtime_rows_payload"));
    assert!(plan
        .lib_rs
        .contains("pub extern \"C\" fn wex_component_runtime_state_init"));
    assert!(plan
        .lib_rs
        .contains("pub extern \"C\" fn Inventory_keyed_list_n4_replace_runtime_rows"));
    assert!(plan
        .lib_rs
        .contains("pub extern \"C\" fn Inventory_keyed_list_n4_runtime_descriptor"));
    assert!(plan
        .lib_rs
        .contains("pub const KEYED_LIST_N4_COMPILED_ROWS"));
    assert!(plan
        .lib_rs
        .contains("pub fn keyed_list_n4_compiled_snapshot()"));
    assert!(plan
        .lib_rs
        .contains("let state = ComponentDataState::from_compiled();"));
    assert!(plan
        .lib_rs
        .contains("let new = state.keyed_list_n4.current.rows;"));
    assert!(plan.lib_rs.contains("pub fn parse_keyed_list_rows_payload"));
    assert!(plan
        .lib_rs
        .contains("Inventory_onClick_n1_keyed_list_n4_descriptor_from_rows"));
    assert!(plan.lib_rs.contains(
        r#"KeyedListItem { key: "product-43", html_template: "<article>Second Product</article>" }"#
    ));
}

// Test scenario: keyed_list_wasm_plan_json_declares_generated_diff_entrypoint.
#[test]
// Test helper: keyed_list_wasm_plan_json_declares_generated_diff_entrypoint.
fn keyed_list_wasm_plan_json_declares_generated_diff_entrypoint() {
    let plan = plan_wasm_from_wex_mir(&interactive_keyed_list_mir()).expect("wasm plan");
    let json = emit_wasm_plan_json(&plan);

    assert!(json.contains(r#""keyed_lists":[{"render_node_id":4"#));
    assert!(json.contains(r#""key_type":"ProductId""#));
    assert!(json.contains(r#""iterable":"products""#));
    assert!(json.contains(r#""iterable_type":"Array<Product>""#));
    assert!(json.contains(r#""state_source":"state Inventory products: Array<Product>""#));
    assert!(json.contains(r#""state_type":"Array<Product>""#));
    assert!(json.contains(r#""item_binding":"product""#));
    assert!(json.contains(r#""item_type":"Product""#));
    assert!(json.contains(r#""key_expr":"product.id""#));
    assert!(json.contains(r#""template_html":"<article>{{product.name}}</article>""#));
    assert!(json.contains(r#""snapshot_key":"product-42""#));
    assert!(json.contains(r#""snapshot_html":"<article>Real Product</article>""#));
    assert!(json.contains(
        r#""snapshot_rows":[{"key":"product-42","html":"<article>Real Product</article>"},{"key":"product-43","html":"<article>Second Product</article>"}]"#
    ));
    assert!(json.contains(r#""diff_entrypoint":"Inventory_keyed_list_n4_compact_payload""#));
    assert!(json
        .contains(r#""transport_entrypoint":"Inventory_keyed_list_n4_transport_from_snapshots""#));
    assert!(json.contains(
        r#""handler_state_entrypoints":["Inventory_onClick_n1_keyed_list_n4_dispatch_with_state"]"#
    ));
    assert!(json.contains(
        r#""host_dispatch_entrypoints":["Inventory_onClick_n1_keyed_list_n4_dispatch_to_host"]"#
    ));
    assert!(json.contains(
        r#""descriptor_entrypoints":["Inventory_onClick_n1_keyed_list_n4_descriptor_from_payload"]"#
    ));
    assert!(json.contains(
        r#""no_arg_descriptor_entrypoints":["Inventory_onClick_n1_keyed_list_n4_descriptor"]"#
    ));
}

// Test scenario: generated_keyed_list_runtime_crate_builds_real_wasm.
#[test]
// Test helper: generated_keyed_list_runtime_crate_builds_real_wasm.
fn generated_keyed_list_runtime_crate_builds_real_wasm() {
    let plan = plan_wasm_from_wex_mir(&interactive_keyed_list_mir()).expect("wasm plan");
    let out_dir = workspace_target_temp_dir("wex-keyed-wasm-ok");
    let output = build_wasm_plan(&plan, &out_dir).expect("keyed wasm build");

    assert!(output.wasm_path.ends_with("inventory_runtime.wasm"));
    assert!(
        fs::metadata(&output.wasm_path)
            .expect("wasm metadata")
            .len()
            > 0
    );
}

// Test scenario: generated_keyed_list_snapshot_transport_runs_in_generated_crate.
#[test]
// Test helper: generated_keyed_list_snapshot_transport_runs_in_generated_crate.
fn generated_keyed_list_snapshot_transport_runs_in_generated_crate() {
    let mut plan = plan_wasm_from_wex_mir(&interactive_keyed_list_mir()).expect("wasm plan");
    plan.lib_rs.push_str(
        r##"
#[cfg(test)]
mod generated_keyed_snapshot_tests {
    use super::*;

    #[derive(Default)]
    struct FakeHost {
        ops: Vec<String>,
    }

    impl RuntimeHost for FakeHost {
        fn attach_listener(&mut self, render_node_id: u32, event: &str) {
            self.ops.push(format!("attach:{render_node_id}:{event}"));
        }

        fn ensure_wasm_ready(&mut self, wasm_entrypoint: &str) {
            self.ops.push(format!("ensure:{wasm_entrypoint}"));
        }

        fn dispatch_handler(&mut self, wasm_entrypoint: &str) {
            self.ops.push(format!("dispatch:{wasm_entrypoint}"));
        }

        fn apply_patch_batch(&mut self, host_binding: &str) {
            self.ops.push(format!("patch_batch:{host_binding}"));
        }

        fn apply_keyed_list_patch(&mut self, render_node_id: u32, key_type: &str, payload: &str) {
            self.ops.push(format!("keyed:{render_node_id}:{key_type}:{payload}"));
        }

        fn detach_listener(&mut self, render_node_id: u32, event: &str) {
            self.ops.push(format!("detach:{render_node_id}:{event}"));
        }

        fn unmount_component(&mut self, render_node_id: u32) {
            self.ops.push(format!("unmount:{render_node_id}"));
        }
    }

    #[test]
    fn descriptor_helper_writes_browser_host_memory_contract() {
        let payload = r#"[["i","a",0,"<article>A</article>"]]"#;
        let ptr = write_keyed_list_descriptor(4, 0, payload).expect("descriptor");

        assert!(ptr > 0);
        unsafe {
            assert_eq!(WEX_KEYED_LIST_DESCRIPTOR[0], 4);
            assert_eq!(WEX_KEYED_LIST_DESCRIPTOR[1], 0);
            assert_eq!(WEX_KEYED_LIST_DESCRIPTOR[3], payload.len() as u32);
            assert_eq!(
                &WEX_KEYED_LIST_PAYLOAD[..payload.len()],
                payload.as_bytes()
            );
        }
    }

    #[test]
    fn descriptor_helper_rejects_oversized_payload() {
        let oversized = "x".repeat(WEX_KEYED_LIST_PAYLOAD_CAP + 1);
        assert_eq!(
            write_keyed_list_descriptor(4, 0, &oversized),
            Err(KeyedListDescriptorError::PayloadTooLarge)
        );
    }

    #[test]
    fn component_data_state_exposes_compiled_rows() {
        let state = ComponentDataState::from_compiled();

        assert_eq!(state.keyed_list_n4.current.rows.len(), 2);
        assert_eq!(state.keyed_list_n4.current.rows[0].key, "product-42");
        assert_eq!(
            state.keyed_list_n4.current.rows[1].html_template,
            "<article>Second Product</article>"
        );
    }

    #[test]
    fn component_runtime_state_owns_and_replaces_rows_without_js() {
        let mut state = ComponentRuntimeState::from_compiled();

        let initial = keyed_list_n4_runtime_rows(&state);
        assert_eq!(initial.len(), 2);
        assert_eq!(initial[0].key, "product-42");
        assert_eq!(
            initial[1].html_template,
            "<article>Second Product</article>"
        );

        let next = [
            KeyedListItem { key: "product-50", html_template: "<article>Runtime Owned</article>" },
            KeyedListItem { key: "product-51", html_template: "<article>Still Rust</article>" },
        ];
        replace_keyed_list_n4_runtime_rows(&mut state, KeyedListSnapshot { rows: &next });

        let updated = keyed_list_n4_runtime_rows(&state);
        assert_eq!(updated.len(), 2);
        assert_eq!(updated[0].key, "product-50");
        assert_eq!(updated[0].html_template, "<article>Runtime Owned</article>");
        assert_eq!(state.keyed_list_n4.current[1].key, "product-51");
    }

    #[test]
    fn exported_runtime_state_abi_replaces_rows_and_describes_current_state() {
        wex_component_runtime_state_init();
        let rows = "product-60\t<article>ABI Runtime</article>\nproduct-61\t<article>ABI Second</article>";
        let replaced = replace_keyed_list_n4_runtime_rows_payload(rows);

        assert_eq!(replaced, 1);

        let state = component_runtime_state_mut();
        let current = keyed_list_n4_runtime_rows(&state);
        assert_eq!(current.len(), 2);
        assert_eq!(current[0].key, "product-60");
        drop(state);

        let ptr = Inventory_keyed_list_n4_runtime_descriptor();
        assert!(ptr > 0);
        unsafe {
            assert_eq!(WEX_KEYED_LIST_DESCRIPTOR[0], 4);
            assert_eq!(WEX_KEYED_LIST_DESCRIPTOR[1], 0);
            let payload_len = WEX_KEYED_LIST_DESCRIPTOR[3] as usize;
            let payload = core::str::from_utf8(&WEX_KEYED_LIST_PAYLOAD[..payload_len])
                .expect("payload utf8");
            assert_eq!(
                payload,
                r#"[["i","product-60",0,"<article>ABI Runtime</article>"],["i","product-61",1,"<article>ABI Second</article>"]]"#
            );
        }
    }

    #[test]
    fn exported_runtime_state_abi_rejects_malformed_rows_without_mutation() {
        wex_component_runtime_state_init();
        let rows = "product-70\t<article>Before Bad Input</article>";
        assert_eq!(replace_keyed_list_n4_runtime_rows_payload(rows), 1);

        let malformed = "missing-tab";
        assert_eq!(replace_keyed_list_n4_runtime_rows_payload(malformed), 0);

        let state = component_runtime_state_mut();
        let current = keyed_list_n4_runtime_rows(&state);
        assert_eq!(current.len(), 1);
        assert_eq!(current[0].key, "product-70");
    }

    #[test]
    fn no_arg_descriptor_export_builds_payload_from_compiled_snapshots() {
        let ptr = Inventory_onClick_n1_keyed_list_n4_descriptor();

        assert!(ptr > 0);
        unsafe {
            assert_eq!(WEX_KEYED_LIST_DESCRIPTOR[0], 4);
            assert_eq!(WEX_KEYED_LIST_DESCRIPTOR[1], 0);
            let payload_len = WEX_KEYED_LIST_DESCRIPTOR[3] as usize;
            let payload = core::str::from_utf8(&WEX_KEYED_LIST_PAYLOAD[..payload_len])
                .expect("payload utf8");
            assert_eq!(
                payload,
                r#"[["i","product-42",0,"<article>Real Product</article>"],["i","product-43",1,"<article>Second Product</article>"]]"#
            );
        }
    }

    #[test]
    fn row_input_parser_builds_runtime_rows_without_js() {
        let rows = "product-44\t<article>Runtime Product</article>\nproduct-45\t<article>Next Runtime Product</article>";
        let rows = parse_keyed_list_rows_payload(rows).expect("rows");
        let old: [KeyedListItem<'static>; 0] = [];
        let payload = Inventory_keyed_list_n4_compact_payload(&old, &rows)
            .expect("compact payload");

        assert_eq!(
            payload,
            r#"[["i","product-44",0,"<article>Runtime Product</article>"],["i","product-45",1,"<article>Next Runtime Product</article>"]]"#
        );
    }

    #[test]
    fn row_input_parser_rejects_malformed_row_bytes() {
        assert_eq!(
            parse_keyed_list_rows_payload("missing-tab"),
            Err(ComponentDataInputError::MissingFieldSeparator)
        );
    }

    #[test]
    fn transport_from_snapshots_returns_target_metadata_and_compact_payload() {
        let old = [
            KeyedListItem { key: "a", html_template: "<article>A</article>" },
            KeyedListItem { key: "b", html_template: "<article>B</article>" },
            KeyedListItem { key: "c", html_template: "<article>C</article>" },
        ];
        let new = [
            KeyedListItem { key: "b", html_template: "<article>B</article>" },
            KeyedListItem { key: "d", html_template: "<article>D</article>" },
            KeyedListItem { key: "a", html_template: "<article>A2</article>" },
        ];

        let transport = Inventory_keyed_list_n4_transport_from_snapshots(
            KeyedListSnapshot { rows: &old },
            KeyedListSnapshot { rows: &new },
        )
        .expect("transport");

        assert_eq!(transport.render_node_id, 4);
        assert_eq!(transport.key_type, "ProductId");
        assert_eq!(
            transport.compact_payload,
            r#"[["m","b",0],["i","d",1,"<article>D</article>"],["u","a",null,"<article>A2</article>"],["d","c"]]"#
        );
    }

    #[test]
    fn handler_state_dispatch_advances_current_snapshot_only_after_success() {
        let initial = [
            KeyedListItem { key: "a", html_template: "<article>A</article>" },
            KeyedListItem { key: "b", html_template: "<article>B</article>" },
        ];
        let next = [
            KeyedListItem { key: "b", html_template: "<article>B</article>" },
            KeyedListItem { key: "c", html_template: "<article>C</article>" },
        ];
        let final_rows = [
            KeyedListItem { key: "c", html_template: "<article>C2</article>" },
        ];
        let duplicate = [
            KeyedListItem { key: "x", html_template: "<article>X</article>" },
            KeyedListItem { key: "x", html_template: "<article>X2</article>" },
        ];
        let mut state = KeyedListState::new(KeyedListSnapshot { rows: &initial });

        let first = Inventory_onClick_n1_keyed_list_n4_dispatch_with_state(
            &mut state,
            KeyedListSnapshot { rows: &next },
        )
        .expect("first dispatch");
        assert_eq!(
            first.compact_payload,
            r#"[["m","b",0],["i","c",1,"<article>C</article>"],["d","a"]]"#
        );
        assert_eq!(state.current.rows[0].key, "b");

        let err = Inventory_onClick_n1_keyed_list_n4_dispatch_with_state(
            &mut state,
            KeyedListSnapshot { rows: &duplicate },
        )
        .expect_err("duplicate keys must fail");
        assert_eq!(
            err,
            KeyedListDiffError::DuplicateNewKey("x".to_string())
        );
        assert_eq!(state.current.rows[0].key, "b");

        let second = Inventory_onClick_n1_keyed_list_n4_dispatch_with_state(
            &mut state,
            KeyedListSnapshot { rows: &final_rows },
        )
        .expect("second dispatch");
        assert_eq!(
            second.compact_payload,
            r#"[["m","c",0],["u","c",null,"<article>C2</article>"],["d","b"]]"#
        );
        assert_eq!(state.current.rows[0].key, "c");
    }

    #[test]
    fn host_dispatch_wrapper_sends_payload_and_updates_state_after_runtime_success() {
        let initial = [
            KeyedListItem { key: "a", html_template: "<article>A</article>" },
            KeyedListItem { key: "b", html_template: "<article>B</article>" },
        ];
        let next = [
            KeyedListItem { key: "b", html_template: "<article>B</article>" },
            KeyedListItem { key: "c", html_template: "<article>C</article>" },
        ];
        let mut state = KeyedListState::new(KeyedListSnapshot { rows: &initial });
        let mut host = FakeHost::default();
        let mut runtime = wex_runtime_wasm::RuntimeEngine::mount(runtime_plan(true))
            .expect("runtime");

        let transport = Inventory_onClick_n1_keyed_list_n4_dispatch_to_host(
            &mut state,
            KeyedListSnapshot { rows: &next },
            &mut runtime,
            &mut host,
        )
        .expect("host dispatch");

        assert_eq!(transport.render_node_id, 4);
        assert_eq!(transport.key_type, "ProductId");
        assert_eq!(state.current.rows[0].key, "b");
        assert_eq!(
            host.ops,
            [
                "ensure:Inventory_onClick_n1",
                "dispatch:Inventory_onClick_n1",
                r#"keyed:4:ProductId:[["m","b",0],["i","c",1,"<article>C</article>"],["d","a"]]"#,
            ]
        );
    }

    #[test]
    fn host_dispatch_wrapper_keeps_state_when_runtime_rejects() {
        let initial = [
            KeyedListItem { key: "a", html_template: "<article>A</article>" },
        ];
        let next = [
            KeyedListItem { key: "b", html_template: "<article>B</article>" },
        ];
        let mut state = KeyedListState::new(KeyedListSnapshot { rows: &initial });
        let mut host = FakeHost::default();
        let mut runtime = wex_runtime_wasm::RuntimeEngine::mount(runtime_plan(false))
            .expect("runtime");

        let err = Inventory_onClick_n1_keyed_list_n4_dispatch_to_host(
            &mut state,
            KeyedListSnapshot { rows: &next },
            &mut runtime,
            &mut host,
        )
        .expect_err("runtime rejection");

        assert_eq!(
            err,
            KeyedListRuntimeDispatchError::Runtime(
                RuntimeError::KeyedListPatchMissing {
                    render_node_id: 4,
                    key_type: "ProductId".to_string()
                }
            )
        );
        assert_eq!(state.current.rows[0].key, "a");
        assert!(host.ops.is_empty());
    }

    #[test]
    fn host_dispatch_wrapper_keeps_state_and_host_clean_when_diff_rejects() {
        let initial = [
            KeyedListItem { key: "a", html_template: "<article>A</article>" },
        ];
        let duplicate = [
            KeyedListItem { key: "x", html_template: "<article>X</article>" },
            KeyedListItem { key: "x", html_template: "<article>X2</article>" },
        ];
        let mut state = KeyedListState::new(KeyedListSnapshot { rows: &initial });
        let mut host = FakeHost::default();
        let mut runtime = wex_runtime_wasm::RuntimeEngine::mount(runtime_plan(true))
            .expect("runtime");

        let err = Inventory_onClick_n1_keyed_list_n4_dispatch_to_host(
            &mut state,
            KeyedListSnapshot { rows: &duplicate },
            &mut runtime,
            &mut host,
        )
        .expect_err("diff rejection");

        assert_eq!(
            err,
            KeyedListRuntimeDispatchError::Diff(
                KeyedListDiffError::DuplicateNewKey("x".to_string())
            )
        );
        assert_eq!(state.current.rows[0].key, "a");
        assert!(host.ops.is_empty());
    }

    fn runtime_plan(with_keyed_list: bool) -> wex_runtime_wasm::RuntimeAdapterPlan<'static> {
        wex_runtime_wasm::RuntimeAdapterPlan {
            component_name: "Inventory",
            core_js_required: false,
            wasm_loading: "defer_until_interactive",
            trigger_events: &["pointerdown", "focusin", "click"],
            readiness_contract: "wasm_ready_before_handler_dispatch",
            dom_handle_policies: &[wex_runtime_wasm::RuntimeDomHandlePolicy {
                handle_id: "Inventory_root_handle",
                render_node_id: 17,
                browser_surface: "Element",
                owner: "ComponentInstance",
                lifetime: "component",
                opaque: true,
                exported: false,
                cleanup_binding: "component.unmount",
            }],
            listener_bindings: &[wex_runtime_wasm::RuntimeListenerBinding {
                render_node_id: 8,
                event: "click",
                wasm_entrypoint: "Inventory_onClick_n1",
            }],
            dispatch_bindings: &[wex_runtime_wasm::RuntimeDispatchBinding {
                render_node_id: 8,
                event: "click",
                wasm_entrypoint: "Inventory_onClick_n1",
                patch_host_binding: "dom.apply_patch_batch",
            }],
            keyed_list_patch_bindings: if with_keyed_list {
                &[wex_runtime_wasm::RuntimeKeyedListPatchBinding {
                    render_node_id: 4,
                    key_type: "ProductId",
                    wasm_entrypoint: "Inventory_onClick_n1",
                    patch_host_binding: "dom.apply_keyed_list_patch",
                }]
            } else {
                &[]
            },
            cleanup_bindings: &[
                wex_runtime_wasm::RuntimeCleanupBinding {
                    render_node_id: 17,
                    binding: "component.unmount",
                },
                wex_runtime_wasm::RuntimeCleanupBinding {
                    render_node_id: 8,
                    binding: "listener.detach",
                },
            ],
        }
    }
}
"##,
    );
    let out_dir = workspace_target_temp_dir("wex-keyed-native-test-ok");
    run_generated_crate_tests(&plan, &out_dir);
}

// Test scenario: generated_runtime_crate_builds_real_wasm.
#[test]
// Test helper: generated_runtime_crate_builds_real_wasm.
fn generated_runtime_crate_builds_real_wasm() {
    let plan = product_card_wasm_plan();
    let out_dir = unique_temp_dir("wex-wasm-ok");
    let output = build_wasm_plan(&plan, &out_dir).expect("wasm build");

    assert!(output.wasm_path.ends_with("productcard_runtime.wasm"));
    assert!(
        fs::metadata(&output.wasm_path)
            .expect("wasm metadata")
            .len()
            > 0
    );
}

// Test scenario: generated_runtime_crate_builds_inside_parent_workspace.
#[test]
// Test helper: generated_runtime_crate_builds_inside_parent_workspace.
fn generated_runtime_crate_builds_inside_parent_workspace() {
    let plan = product_card_wasm_plan();
    let out_dir = workspace_target_temp_dir("wex-wasm-nested-ok");
    let output = build_wasm_plan(&plan, &out_dir).expect("wasm build inside workspace");

    assert!(output.wasm_path.ends_with("productcard_runtime.wasm"));
    assert!(
        fs::metadata(&output.wasm_path)
            .expect("wasm metadata")
            .len()
            > 0
    );
}

// Test scenario: wasm_build_failure_returns_structured_error.
#[test]
// Test helper: wasm_build_failure_returns_structured_error.
fn wasm_build_failure_returns_structured_error() {
    let mut plan = product_card_wasm_plan();
    plan.lib_rs = "this is not rust".to_string();
    let out_dir = unique_temp_dir("wex-wasm-bad");
    let err = build_wasm_plan(&plan, &out_dir).expect_err("bad crate must fail");

    assert!(matches!(
        err,
        WasmBuildError::BuildFailed {
            status: Some(_),
            stderr: _
        }
    ));
}

// Test helper: product_card_wasm_plan.
fn product_card_wasm_plan() -> WasmPlan {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    plan_wasm(&render.components[0]).expect("wasm plan")
}

// Test helper: click_counter_wasm_plan.
fn click_counter_wasm_plan() -> WasmPlan {
    let source = SourceFile::new(
        "ClickCounter.wex",
        "page ClickCounter { state count: Int = 0 view { button(onClick: event => count = count + 1) { text(\"Increment\") } text(count) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    plan_wasm(&render.components[0]).expect("wasm plan")
}

// Test helper: input_counter_wasm_plan.
fn input_counter_wasm_plan() -> WasmPlan {
    let source = SourceFile::new(
        "InputCounter.wex",
        "page InputCounter { state count: Int = 0 view { input(onInput: event => count += 1, aria-label: \"Filter\") text(count) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    plan_wasm(&render.components[0]).expect("wasm plan")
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

// Test helper: unique_temp_dir.
fn unique_temp_dir(prefix: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::env::temp_dir().join(format!("{prefix}-{nanos}"))
}

// Test helper: workspace_target_temp_dir.
fn workspace_target_temp_dir(prefix: &str) -> std::path::PathBuf {
    let nanos = SystemTime::now()
        .duration_since(SystemTime::UNIX_EPOCH)
        .expect("clock")
        .as_nanos();
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("target")
        .join(format!("{prefix}-{nanos}"))
}

// Test helper: run_generated_crate_tests.
fn run_generated_crate_tests(plan: &WasmPlan, out_dir: &std::path::Path) {
    let src_dir = out_dir.join("src");
    fs::create_dir_all(&src_dir).expect("create generated src dir");
    fs::write(out_dir.join("Cargo.toml"), &plan.cargo_toml).expect("write generated manifest");
    fs::write(src_dir.join("lib.rs"), &plan.lib_rs).expect("write generated lib");

    let output = Command::new("cargo")
        .arg("test")
        .arg("--")
        .arg("--test-threads=1")
        .current_dir(out_dir)
        .output()
        .expect("run generated cargo test");

    assert!(
        output.status.success(),
        "generated crate tests failed\nstdout:\n{}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

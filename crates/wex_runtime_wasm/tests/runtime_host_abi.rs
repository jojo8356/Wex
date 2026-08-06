use std::collections::HashSet;

use wex_runtime_wasm::{runtime_host_imports, RuntimeHostOperation, RUNTIME_HOST_IMPORT_MODULE};

// Test scenario: browser_host_import_abi_declares_minimal_runtime_operations.
#[test]
// Test helper: browser_host_import_abi_declares_minimal_runtime_operations.
fn browser_host_import_abi_declares_minimal_runtime_operations() {
    let imports = runtime_host_imports();
    let operations = imports
        .iter()
        .map(|import| import.operation)
        .collect::<HashSet<_>>();

    assert_eq!(imports.len(), 7);
    assert_eq!(
        operations,
        HashSet::from([
            RuntimeHostOperation::AttachListener,
            RuntimeHostOperation::EnsureWasmReady,
            RuntimeHostOperation::DispatchHandler,
            RuntimeHostOperation::ApplyPatchBatch,
            RuntimeHostOperation::ApplyKeyedListPatch,
            RuntimeHostOperation::DetachListener,
            RuntimeHostOperation::UnmountComponent,
        ])
    );
}

// Test scenario: browser_host_import_abi_uses_one_non_js_core_module.
#[test]
// Test helper: browser_host_import_abi_uses_one_non_js_core_module.
fn browser_host_import_abi_uses_one_non_js_core_module() {
    for import in runtime_host_imports() {
        assert_eq!(import.module, RUNTIME_HOST_IMPORT_MODULE);
        assert!(!import.module.contains("js"));
        assert!(!import.name.contains("js"));
        assert!(import.results.is_empty());
    }
}

// Test scenario: browser_host_import_abi_uses_numeric_wasm_boundary_params.
#[test]
// Test helper: browser_host_import_abi_uses_numeric_wasm_boundary_params.
fn browser_host_import_abi_uses_numeric_wasm_boundary_params() {
    for import in runtime_host_imports() {
        assert!(
            import.params.iter().all(|param| param.ends_with(":u32")),
            "host import {} has non-numeric params: {:?}",
            import.name,
            import.params
        );
    }
}

// Test scenario: keyed_list_patch_import_carries_payload_pointer_and_length.
#[test]
// Test helper: keyed_list_patch_import_carries_payload_pointer_and_length.
fn keyed_list_patch_import_carries_payload_pointer_and_length() {
    let import = runtime_host_imports()
        .iter()
        .find(|import| import.operation == RuntimeHostOperation::ApplyKeyedListPatch)
        .expect("keyed list patch import");

    assert_eq!(
        import.params,
        [
            "render_node_id:u32",
            "key_type_id:u32",
            "payload_ptr:u32",
            "payload_len:u32"
        ]
    );
}

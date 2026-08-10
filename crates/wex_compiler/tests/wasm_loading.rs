use wex_compiler::{
    check_program, emit_wasm_loading_manifest_json, lower_program_to_render_ir, parse_source,
    plan_wasm, plan_wasm_loading_manifest, SourceFile,
};

// Test scenario: product_card_wasm_loading_manifest_defers_wasm.
#[test]
// Test helper: product_card_wasm_loading_manifest_defers_wasm.
fn product_card_wasm_loading_manifest_defers_wasm() {
    let manifest = product_card_wasm_loading_manifest();

    assert_eq!(manifest.component_name, "ProductCard");
    assert_eq!(manifest.wasm, "ProductCard.wasm");
    assert_eq!(manifest.loading, "defer_until_interactive");
    assert_eq!(manifest.instantiate, "instantiateStreaming");
    assert_eq!(manifest.mime, "application/wasm");
    assert_eq!(manifest.fallback, "array_buffer_instantiate");
    assert_eq!(
        manifest.trigger_events,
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
        manifest.readiness_contract,
        "wasm_ready_before_handler_dispatch"
    );
    assert!(!manifest.preload);
    assert!(!manifest.blocks_first_render);
}

// Test scenario: wasm_loading_manifest_json_is_machine_readable.
#[test]
// Test helper: wasm_loading_manifest_json_is_machine_readable.
fn wasm_loading_manifest_json_is_machine_readable() {
    let json = emit_wasm_loading_manifest_json(&product_card_wasm_loading_manifest());

    assert!(json.contains(r#""wasm":"ProductCard.wasm""#));
    assert!(json.contains(r#""instantiate":"instantiateStreaming""#));
    assert!(json.contains(r#""mime":"application/wasm""#));
    assert!(json.contains(r#""fallback":"array_buffer_instantiate""#));
    assert!(json.contains(r#""blocks_first_render":false"#));
    assert!(json.contains(
        r#""trigger_events":["pointerdown","focusin","click","input","change","submit"]"#
    ));
    assert!(json.contains(r#""readiness_contract":"wasm_ready_before_handler_dispatch""#));
}

// Test helper: product_card_wasm_loading_manifest.
fn product_card_wasm_loading_manifest() -> wex_compiler::WasmLoadingManifest {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let wasm = plan_wasm(&render.components[0]).expect("wasm");
    plan_wasm_loading_manifest(&wasm)
}

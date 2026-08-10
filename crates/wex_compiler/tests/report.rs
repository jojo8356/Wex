use wex_compiler::{
    check_program, emit_report_json, lower_program_to_render_ir, parse_source, plan_bindings,
    plan_css, plan_html, plan_patch_from_wex_mir, plan_report, plan_static_wasm_from_wex_mir,
    plan_static_wasm_loading_manifest, plan_tailwind, plan_wasm, plan_wasm_loading_manifest,
    plan_wex_mir, split_interactivity, OutputReport, ReportInputs, SourceFile,
};

// Test scenario: product_card_report_has_versioned_schema_and_outputs.
#[test]
// Test helper: product_card_report_has_versioned_schema_and_outputs.
fn product_card_report_has_versioned_schema_and_outputs() {
    let report = product_card_report_json();

    assert!(report.contains(r#""schema_version":"wex.report.v1""#));
    assert!(report.contains(r#""html":"ProductCard.html""#));
    assert!(report.contains(r#""css":"ProductCard.css""#));
    assert!(report.contains(r#""deferred_css":"ProductCard.deferred.css""#));
    assert!(report.contains(r#""sitemap":"sitemap-index.xml""#));
    assert!(report.contains(r#""wasm":"ProductCard.wasm""#));
    assert!(report.contains(r#""bindings":"ProductCard.bindings.json""#));
    assert!(report.contains(r#""patch_plan":"ProductCard.patch.json""#));
    assert!(report.contains(r#""patch_buffer_compact":"ProductCard.patchc.json""#));
    assert!(report.contains(r#""wasm_loading_manifest":"ProductCard.wexload.json""#));
    assert!(report.contains(r#""runtime_adapter":"ProductCard.runtime.json""#));
    assert!(report.contains(r#""runtime_adapter_compact":"ProductCard.runtimec.json""#));
    assert!(report.contains(r#""browser_host_adapter":"ProductCard.host.js""#));
}

// Test scenario: output_report_entries_match_deserialized_report_json_outputs.
#[test]
// Test helper: output_report_entries_match_deserialized_report_json_outputs.
fn output_report_entries_match_deserialized_report_json_outputs() {
    let report = product_card_report_json();
    let report_json: serde_json::Value = serde_json::from_str(&report).expect("report json");
    let outputs_json = report_json.get("outputs").cloned().expect("outputs object");
    let outputs = serde_json::from_value::<OutputReport>(outputs_json).expect("output report");
    let mut iterated = outputs
        .entries()
        .map(|(artifact, output)| (artifact.json_key(), output))
        .collect::<Vec<_>>();
    iterated.sort_unstable_by_key(|(key, _)| *key);

    assert_eq!(
        iterated,
        vec![
            ("bindings", "ProductCard.bindings.json"),
            ("browser_host_adapter", "ProductCard.host.js"),
            ("css", "ProductCard.css"),
            ("deferred_css", "ProductCard.deferred.css"),
            ("html", "ProductCard.html"),
            ("patch_buffer_compact", "ProductCard.patchc.json"),
            ("patch_plan", "ProductCard.patch.json"),
            ("runtime_adapter", "ProductCard.runtime.json"),
            ("runtime_adapter_compact", "ProductCard.runtimec.json"),
            ("sitemap", "sitemap-index.xml"),
            ("wasm", "ProductCard.wasm"),
            ("wasm_loading_manifest", "ProductCard.wexload.json"),
        ]
    );
}

// Test scenario: product_card_report_proves_zero_core_js.
#[test]
// Test helper: product_card_report_proves_zero_core_js.
fn product_card_report_proves_zero_core_js() {
    let report = product_card_report_json();

    assert!(report.contains(r#""js_dependency":[]"#));
    assert!(report.contains(r#""js_dependency_bytes":0"#));
    assert!(report.contains(r#""uses_application_js":false"#));
    assert!(report.contains(r#""uses_js_framework_runtime":false"#));
    assert!(report.contains(r#""community_extensions_js":{"allowed":true,"core":false"#));
}

// Test scenario: report_entries_are_traceable_to_render_node_ids.
#[test]
// Test helper: report_entries_are_traceable_to_render_node_ids.
fn report_entries_are_traceable_to_render_node_ids() {
    let report = product_card_report_json();

    assert!(report.contains(r#""html_nodes":[{"render_node_id":1"#));
    assert!(report.contains(r#""inline_styles":[{"render_node_id":1"#));
    assert!(report.contains(r#""name":"click.event","render_node_id":"#));
    assert!(report.contains(r#""name":"component.unmount","render_node_id":"#));
    assert!(report.contains(r#""handlers":[{"event":"onClick","render_node_id":"#));
}

// Test scenario: report_declares_capability_tables_and_fallback_strategies.
#[test]
// Test helper: report_declares_capability_tables_and_fallback_strategies.
fn report_declares_capability_tables_and_fallback_strategies() {
    let report = product_card_report_json();

    assert!(report.contains(r#""html_capabilities":"html_capabilities.v1""#));
    assert!(report.contains(r#""css_capabilities":"css_capabilities.v1""#));
    assert!(report.contains(r#""web_api_bindings":"web_api_bindings.v1""#));
    assert!(report.contains(r#""browser_baseline":"browser_baseline.v1""#));
    assert!(report.contains(r#""strategy":"native_html""#));
    assert!(report.contains(r#""strategy":"native_css""#));
    assert!(report.contains(r#""strategy":"wasm""#));
    assert!(report.contains(r#""strategy":"wasm+web_api_binding""#));
    assert!(report.contains(r#""baseline":{"name":"modern_evergreen""#));
    assert!(report.contains(r#""requires_wasm":true"#));
}

// Test scenario: report_declares_astro_like_static_seo_metadata.
#[test]
// Test helper: report_declares_astro_like_static_seo_metadata.
fn report_declares_astro_like_static_seo_metadata() {
    let report = product_card_report_json();

    assert!(report.contains(r#""name":"seo_metadata","strategy":"static_head_html""#));
    assert!(report.contains(r#""seo":{"prerendered_html":true,"head_static":true"#));
    assert!(report.contains(r#""title":"ProductCard - Wex""#));
    assert!(report.contains(r#""description":"Page produit prerendered avec SEO statique Wex.""#));
    assert!(report.contains(r#""canonical":"https://wex.dev/products/product-card""#));
    assert!(report.contains(r#""lang":"fr""#));
    assert!(report.contains(r#""image":"https://wex.dev/og/product-card.png""#));
    assert!(report.contains(r#""sitemap":"/sitemap-index.xml""#));
    assert!(report.contains(r#""open_graph":true"#));
    assert!(report.contains(r#""social_preview_static":true"#));
}

// Test scenario: report_declares_performance_hydration_and_transfer_sizes.
#[test]
// Test helper: report_declares_performance_hydration_and_transfer_sizes.
fn report_declares_performance_hydration_and_transfer_sizes() {
    let report = product_card_report_json();

    assert!(report.contains(r#""performance":{"#));
    assert!(report.contains(r#""hydration":{"#));
    assert!(report.contains(r#""strategy":"none_for_static_nodes""#));
    assert!(report.contains(r#""static_nodes":["#));
    assert!(report.contains(r#""interactive_nodes":["#));
    assert!(report.contains(r#""initial_transfer":{"#));
    assert!(report.contains(r#""html_bytes":"#));
    assert!(report.contains(r#""css_bytes":"#));
    assert!(report.contains(r#""critical_css_bytes":"#));
    assert!(report.contains(r#""deferred_css_bytes":0"#));
    assert!(report.contains(r#""wasm_bytes":0"#));
    assert!(report.contains(r#""js_bytes":0"#));
    assert!(report.contains(r#""loading":{"#));
    assert!(report.contains(r#""parser_blocking_script_bytes":0"#));
    assert!(report.contains(r#""wasm_blocks_first_render":false"#));
    assert!(report.contains(r#""wasm_instantiate_strategy":"instantiateStreaming""#));
    assert!(report.contains(r#""wasm_mime_required":"application/wasm""#));
    assert!(report.contains(
        r#""wasm_lazy_trigger_events":["pointerdown","focusin","click","input","change","submit"]"#
    ));
    assert!(report.contains(r#""wasm_readiness_contract":"wasm_ready_before_handler_dispatch""#));
    assert!(report.contains(r#""runtime":{"#));
    assert!(report.contains(r#""event_listener_count":1"#));
    assert!(report.contains(r#""host_boundary_call_sites":1"#));
    assert!(report.contains(r#""patch_ops_max_per_interaction":1"#));
    assert!(report.contains(r#""dom_batching_strategy":"single_host_call_per_interaction""#));
    assert!(report.contains(r#""long_task_budget_ms":50"#));
    assert!(report.contains(r#""inp_budget_ms":200"#));
    assert!(report.contains(r#""memory":{"#));
    assert!(report.contains(r#""dom_handles":1"#));
    assert!(report.contains(r#""dom_handle_policy":["#));
    assert!(report.contains(r#""handle_id":"ProductCard_root_handle""#));
    assert!(report.contains(r#""owner":"ComponentInstance""#));
    assert!(report.contains(r#""lifetime":"component""#));
    assert!(report.contains(r#""opaque":true"#));
    assert!(report.contains(r#""exported":false"#));
    assert!(report.contains(r#""listener_cleanup_complete":true"#));
    assert!(report.contains(r#""patch_buffer_reused":true"#));
}

// Test scenario: static_product_list_report_declares_no_wasm_or_host_adapter_outputs.
#[test]
// Test helper: static_product_list_report_declares_no_wasm_or_host_adapter_outputs.
fn static_product_list_report_declares_no_wasm_or_host_adapter_outputs() {
    let source = SourceFile::new(
        "ProductList.wex",
        include_str!("../../../fixtures/ProductList.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let component = &render.components[0];
    let html = plan_html(component).expect("html");
    let css = plan_css(component).expect("css");
    let mir = plan_wex_mir(component).expect("wex mir");
    let patch = plan_patch_from_wex_mir(&mir);
    let wasm = plan_static_wasm_from_wex_mir(&mir);
    let wasm_loading = plan_static_wasm_loading_manifest(&wasm.component_name);
    let bindings = plan_bindings(component, &wasm).expect("bindings");
    let tailwind = plan_tailwind(component).expect("tailwind");
    let interactivity = split_interactivity(component);

    let report = plan_report(ReportInputs {
        component,
        html: &html,
        css: &css,
        wasm: &wasm,
        bindings: &bindings,
        tailwind: &tailwind,
        interactivity: &interactivity,
        patch_plan: &patch,
        wasm_loading: &wasm_loading,
        source: "ProductList.wex",
    })
    .expect("report");
    let report = emit_report_json(&report);

    assert!(report.contains(r#""wasm":"""#));
    assert!(report.contains(r#""wasm_loading_manifest":"""#));
    assert!(report.contains(r#""runtime_adapter":"""#));
    assert!(report.contains(r#""runtime_adapter_compact":"""#));
    assert!(report.contains(r#""browser_host_adapter":"""#));
    assert!(report.contains(r#""requires_wasm":false"#));
    assert!(report.contains(r#""requires_event_target":false"#));
    assert!(report.contains(r#""dom_handles":0"#));
    assert!(report.contains(r#""dom_handle_policy":[]"#));
    assert!(report.contains(r#""wasm_lazy_trigger_events":[]"#));
    assert!(report.contains(r#""wasm_readiness_contract":"not_required""#));
    assert!(!report.contains(r#""name":"handler","strategy":"wasm""#));
    assert!(!report.contains(r#""strategy":"wasm+web_api_binding""#));
}

// Test helper: product_card_report_json.
fn product_card_report_json() -> String {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let component = &render.components[0];
    let html = plan_html(component).expect("html");
    let css = plan_css(component).expect("css");
    let mir = plan_wex_mir(component).expect("wex mir");
    let patch = plan_patch_from_wex_mir(&mir);
    let wasm = plan_wasm(component).expect("wasm");
    let wasm_loading = plan_wasm_loading_manifest(&wasm);
    let bindings = plan_bindings(component, &wasm).expect("bindings");
    let tailwind = plan_tailwind(component).expect("tailwind");
    let interactivity = split_interactivity(component);

    let report = plan_report(ReportInputs {
        component,
        html: &html,
        css: &css,
        wasm: &wasm,
        bindings: &bindings,
        tailwind: &tailwind,
        interactivity: &interactivity,
        patch_plan: &patch,
        wasm_loading: &wasm_loading,
        source: "ProductCard.wex",
    })
    .expect("report");

    emit_report_json(&report)
}

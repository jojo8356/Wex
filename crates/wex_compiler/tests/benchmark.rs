use wex_compiler::{
    emit_benchmark_run_json, emit_benchmark_suite_json, plan_default_benchmark_suite,
    BenchmarkRunMetrics, BenchmarkRunReport, BenchmarkRunVerdict,
};

// Test scenario: default_benchmark_suite_tracks_loading_and_runtime_metrics.
#[test]
// Test helper: default_benchmark_suite_tracks_loading_and_runtime_metrics.
fn default_benchmark_suite_tracks_loading_and_runtime_metrics() {
    let plan = plan_default_benchmark_suite();

    assert_eq!(plan.name, "wex.component-rendering.performance.v1");
    assert!(plan.baselines.contains(&"manual-html-css".to_string()));
    assert!(plan.baselines.contains(&"react-hydrated".to_string()));
    assert!(plan.baselines.contains(&"svelte-compiled".to_string()));
    assert!(plan.metrics.contains(&"lcp_ms".to_string()));
    assert!(plan.metrics.contains(&"inp_synthetic_ms".to_string()));
    assert!(plan
        .metrics
        .contains(&"wasm_download_compile_instantiate_ms".to_string()));
    assert!(plan.metrics.contains(&"initial_transfer_bytes".to_string()));
    assert!(plan.metrics.contains(&"host_adapter_js_bytes".to_string()));
    assert!(plan
        .metrics
        .contains(&"host_adapter_runtime_compact_bytes".to_string()));
    assert!(plan
        .metrics
        .contains(&"deferred_interactivity_transfer_bytes".to_string()));
    assert!(plan
        .metrics
        .contains(&"total_application_transfer_bytes".to_string()));
    assert!(plan.metrics.contains(&"seo_static_head".to_string()));
    assert!(plan
        .metrics
        .contains(&"seo_social_preview_static".to_string()));
    assert_eq!(plan.scenarios.len(), 7);
}

// Test scenario: benchmark_suite_json_is_machine_readable.
#[test]
// Test helper: benchmark_suite_json_is_machine_readable.
fn benchmark_suite_json_is_machine_readable() {
    let json = emit_benchmark_suite_json(&plan_default_benchmark_suite());

    assert!(json.contains(r#""name":"wex.component-rendering.performance.v1""#));
    assert!(json.contains(r#""react-hydrated""#));
    assert!(json.contains(r#""initial_transfer_bytes""#));
    assert!(json.contains(r#""id":"S2""#));
}

// Test scenario: benchmark_run_json_reports_loading_and_runtime_verdicts.
#[test]
// Test helper: benchmark_run_json_reports_loading_and_runtime_verdicts.
fn benchmark_run_json_reports_loading_and_runtime_verdicts() {
    let json = emit_benchmark_run_json(&BenchmarkRunReport {
        schema_version: "wex.benchmark-run.v1".to_string(),
        suite_name: "wex.component-rendering.performance.v1".to_string(),
        component_name: "ProductCard".to_string(),
        source_report: "report.json".to_string(),
        dist_dir: "dist".to_string(),
        metrics: BenchmarkRunMetrics {
            html_bytes: 100,
            css_bytes: 50,
            critical_css_bytes: 50,
            deferred_css_bytes: 0,
            wasm_bytes: 500,
            js_bytes: 0,
            host_adapter_js_bytes: 25,
            host_adapter_runtime_json_bytes: 75,
            host_adapter_runtime_compact_bytes: 40,
            host_adapter_patch_json_bytes: 25,
            host_adapter_patch_compact_bytes: 10,
            initial_transfer_bytes: 150,
            initial_request_count: 2,
            deferred_interactivity_transfer_bytes: 575,
            deferred_interactivity_request_count: 4,
            total_application_transfer_bytes: 725,
            total_application_request_count: 6,
            parser_blocking_script_bytes: 0,
            wasm_blocks_first_render: false,
            event_listener_count: 1,
            host_boundary_call_sites: 1,
            patch_ops_max_per_interaction: 1,
            seo_static_head: true,
            seo_social_preview_static: true,
            seo_social_preview_image: true,
        },
        verdict: BenchmarkRunVerdict {
            loading_grade: "pass".to_string(),
            runtime_grade: "pass".to_string(),
            zero_js_core: true,
            wasm_first_interactivity: true,
        },
    });

    assert!(json.contains(r#""schema_version":"wex.benchmark-run.v1""#));
    assert!(json.contains(r#""host_adapter_js_bytes":25"#));
    assert!(json.contains(r#""host_adapter_runtime_json_bytes":75"#));
    assert!(json.contains(r#""host_adapter_runtime_compact_bytes":40"#));
    assert!(json.contains(r#""host_adapter_patch_json_bytes":25"#));
    assert!(json.contains(r#""host_adapter_patch_compact_bytes":10"#));
    assert!(json.contains(r#""initial_transfer_bytes":150"#));
    assert!(json.contains(r#""deferred_interactivity_transfer_bytes":575"#));
    assert!(json.contains(r#""total_application_transfer_bytes":725"#));
    assert!(json.contains(r#""seo_static_head":true"#));
    assert!(json.contains(r#""seo_social_preview_static":true"#));
    assert!(json.contains(r#""seo_social_preview_image":true"#));
    assert!(json.contains(r#""loading_grade":"pass""#));
    assert!(json.contains(r#""zero_js_core":true"#));
}

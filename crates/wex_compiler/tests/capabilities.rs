use wex_compiler::{
    browser_baseline_v1_json, css_capabilities_v1_json, html_capabilities_v1_json,
    is_css_capability_supported, is_html_capability_supported, is_report_strategy_allowed,
    is_web_api_binding_supported, web_api_bindings_v1_json, BrowserBaseline,
};

// Test scenario: capability_json_tables_are_versioned_and_inspectable.
#[test]
// Test helper: capability_json_tables_are_versioned_and_inspectable.
fn capability_json_tables_are_versioned_and_inspectable() {
    assert!(html_capabilities_v1_json().contains(r#""version":"html_capabilities.v1""#));
    assert!(css_capabilities_v1_json().contains(r#""version":"css_capabilities.v1""#));
    assert!(web_api_bindings_v1_json().contains(r#""version":"web_api_bindings.v1""#));
    assert!(browser_baseline_v1_json().contains(r#""version":"browser_baseline.v1""#));
}

// Test scenario: rust_maps_match_mvp_supported_features.
#[test]
// Test helper: rust_maps_match_mvp_supported_features.
fn rust_maps_match_mvp_supported_features() {
    assert!(is_html_capability_supported("article"));
    assert!(is_html_capability_supported("button"));
    assert!(is_css_capability_supported("display"));
    assert!(is_css_capability_supported("gap"));
    assert!(is_web_api_binding_supported("click.event"));
    assert!(is_web_api_binding_supported("input.event"));
    assert!(is_web_api_binding_supported("change.event"));
    assert!(is_web_api_binding_supported("submit.event"));
    assert!(is_web_api_binding_supported("dom.apply_keyed_list_patch"));
    assert!(is_web_api_binding_supported("dom.apply_patch_batch"));
    assert!(is_web_api_binding_supported("listener.detach"));
}

// Test scenario: rust_maps_reject_unknown_features.
#[test]
// Test helper: rust_maps_reject_unknown_features.
fn rust_maps_reject_unknown_features() {
    assert!(!is_html_capability_supported("marquee"));
    assert!(!is_css_capability_supported("behavior"));
    assert!(!is_web_api_binding_supported("window.eval"));
}

// Test scenario: report_strategies_allow_only_non_js_core_paths.
#[test]
// Test helper: report_strategies_allow_only_non_js_core_paths.
fn report_strategies_allow_only_non_js_core_paths() {
    assert!(is_report_strategy_allowed("native_html"));
    assert!(is_report_strategy_allowed("native_css"));
    assert!(is_report_strategy_allowed("wasm"));
    assert!(is_report_strategy_allowed("wasm+web_api_binding"));
    assert!(is_report_strategy_allowed("static_head_html"));
    assert!(is_report_strategy_allowed("adapter"));
    assert!(is_report_strategy_allowed("rejected"));
    assert!(!is_report_strategy_allowed("unsupported"));
    assert!(!is_report_strategy_allowed("optional_javascript"));
}

// Test scenario: browser_baseline_is_modern_evergreen.
#[test]
// Test helper: browser_baseline_is_modern_evergreen.
fn browser_baseline_is_modern_evergreen() {
    let baseline = BrowserBaseline::v1();

    assert_eq!(baseline.version, "browser_baseline.v1");
    assert_eq!(baseline.name, "modern_evergreen");
    assert!(baseline.requires_wasm);
    assert!(baseline.requires_event_target);
}

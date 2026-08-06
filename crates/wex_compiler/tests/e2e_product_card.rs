use std::{
    fs,
    path::{Path, PathBuf},
    time::{SystemTime, UNIX_EPOCH},
};

use wex_compiler::{
    build_wasm_plan, check_program, emit_css, emit_html, emit_patch_plan_json, emit_report_json,
    emit_runtime_adapter_json, emit_wasm_loading_manifest_json, lower_program_to_hir,
    lower_program_to_render_ir, parse_source, plan_bindings, plan_css, plan_html,
    plan_patch_from_wex_mir, plan_report, plan_runtime_adapter, plan_tailwind, plan_wasm,
    plan_wasm_loading_manifest, plan_wex_mir, record_wasm_artifact_size, split_interactivity,
    validate_build_artifact_policy, validate_critical_css_budget,
    validate_host_boundary_call_budget, validate_report_policy, validate_wasm_size_budget,
    DiagnosticCode, FeatureReport, ReportInputs, SourceFile,
};

// Test scenario: product_card_end_to_end_writes_artifacts_and_proves_zero_js.
#[test]
// Test helper: product_card_end_to_end_writes_artifacts_and_proves_zero_js.
fn product_card_end_to_end_writes_artifacts_and_proves_zero_js() {
    let source = fixture_source("ProductCard.wex");
    let source_file = SourceFile::new("ProductCard.wex", source);
    let program = parse_source(&source_file).expect("parse");
    let hir = lower_program_to_hir(&program);
    assert_eq!(hir.components.len(), 1);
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
    let runtime_adapter = plan_runtime_adapter(&bindings, &patch, &wasm_loading);
    let tailwind = plan_tailwind(component).expect("tailwind");
    let interactivity = split_interactivity(component);
    let mut report = plan_report(ReportInputs {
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

    validate_report_policy(&report).expect("policy");

    let out_dir = temp_dir("wex-product-card-e2e");
    let wasm_build_dir = out_dir.join("wasm-build");
    let wasm_output = build_wasm_plan(&wasm, &wasm_build_dir).expect("wasm build");
    let wasm_bytes = fs::metadata(&wasm_output.wasm_path)
        .expect("wasm metadata")
        .len();
    record_wasm_artifact_size(&mut report, wasm_bytes);
    fs::write(out_dir.join("ProductCard.html"), emit_html(&html)).expect("write html");
    fs::write(out_dir.join("ProductCard.css"), emit_css(&css)).expect("write css");
    fs::write(out_dir.join("ProductCard.deferred.css"), "").expect("write deferred css");
    fs::copy(wasm_output.wasm_path, out_dir.join("ProductCard.wasm")).expect("copy wasm");
    fs::write(
        out_dir.join("ProductCard.patch.json"),
        emit_patch_plan_json(&patch),
    )
    .expect("write patch");
    fs::write(
        out_dir.join("ProductCard.wexload.json"),
        emit_wasm_loading_manifest_json(&wasm_loading),
    )
    .expect("write wasm loading manifest");
    fs::write(
        out_dir.join("ProductCard.runtime.json"),
        emit_runtime_adapter_json(&runtime_adapter),
    )
    .expect("write runtime adapter");
    fs::write(out_dir.join("report.json"), emit_report_json(&report)).expect("write report");

    assert!(out_dir.join("ProductCard.html").is_file());
    assert!(out_dir.join("ProductCard.css").is_file());
    assert!(out_dir.join("ProductCard.deferred.css").is_file());
    assert!(out_dir.join("ProductCard.wasm").is_file());
    assert!(out_dir.join("ProductCard.patch.json").is_file());
    assert!(out_dir.join("ProductCard.wexload.json").is_file());
    assert!(out_dir.join("ProductCard.runtime.json").is_file());
    assert!(out_dir.join("report.json").is_file());

    let report_json = fs::read_to_string(out_dir.join("report.json")).expect("read report");
    assert!(report_json.contains(r#""js_dependency":[]"#));
    assert!(report_json.contains(r#""js_dependency_bytes":0"#));
}

// Test scenario: performance_budget_helpers_accept_product_card_thresholds.
#[test]
// Test helper: performance_budget_helpers_accept_product_card_thresholds.
fn performance_budget_helpers_accept_product_card_thresholds() {
    let mut report = product_card_report();
    report.performance.initial_transfer.wasm_bytes = 1;

    validate_critical_css_budget(&report, 1000).expect("critical css budget");
    validate_wasm_size_budget(&report, 1000).expect("wasm budget");
    validate_host_boundary_call_budget(&report, 1).expect("host boundary budget");
}

// Test scenario: performance_budget_helpers_reject_tight_thresholds.
#[test]
// Test helper: performance_budget_helpers_reject_tight_thresholds.
fn performance_budget_helpers_reject_tight_thresholds() {
    let mut report = product_card_report();
    report.performance.initial_transfer.wasm_bytes = 10;

    let css_err = validate_critical_css_budget(&report, 1).expect_err("critical css fails");
    assert!(css_err.message.contains("critical CSS budget"));

    let wasm_err = validate_wasm_size_budget(&report, 1).expect_err("wasm fails");
    assert!(wasm_err.message.contains("Wasm size budget"));

    let host_err = validate_host_boundary_call_budget(&report, 0).expect_err("host boundary fails");
    assert!(host_err.message.contains("host boundary call budget"));
}

// Test scenario: negative_security_and_a11y_fixtures_fail_with_expected_diagnostics.
#[test]
// Test helper: negative_security_and_a11y_fixtures_fail_with_expected_diagnostics.
fn negative_security_and_a11y_fixtures_fail_with_expected_diagnostics() {
    assert_fixture_diagnostic("dangerous-href.wex", DiagnosticCode::DangerousUrl);
    assert_fixture_diagnostic(
        "icon-button-no-name.wex",
        DiagnosticCode::MissingInteractiveName,
    );
}

// Test scenario: report_policy_gate_rejects_core_js_dependency.
#[test]
// Test helper: report_policy_gate_rejects_core_js_dependency.
fn report_policy_gate_rejects_core_js_dependency() {
    let mut report = product_card_report();
    report.core.js_dependency.push("react".to_string());

    let err = validate_report_policy(&report).expect_err("core JS must fail");
    assert!(err.message.contains("core JS dependency"));
}

// Test scenario: report_policy_gate_rejects_unapproved_binding.
#[test]
// Test helper: report_policy_gate_rejects_unapproved_binding.
fn report_policy_gate_rejects_unapproved_binding() {
    let mut report = product_card_report();
    report.evidence.bindings[0].approved_by_architecture = false;

    let err = validate_report_policy(&report).expect_err("unapproved binding must fail");
    assert!(err.message.contains("not approved"));
}

// Test scenario: report_policy_gate_rejects_unsupported_feature_strategy.
#[test]
// Test helper: report_policy_gate_rejects_unsupported_feature_strategy.
fn report_policy_gate_rejects_unsupported_feature_strategy() {
    let mut report = product_card_report();
    report.features.push(FeatureReport {
        name: "css.paint-worklet".to_string(),
        strategy: "unsupported".to_string(),
    });

    let err = validate_report_policy(&report).expect_err("unsupported feature must fail");
    assert!(err.message.contains("unsupported strategy"));
}

// Test scenario: report_policy_gate_rejects_optional_javascript_core_strategy.
#[test]
// Test helper: report_policy_gate_rejects_optional_javascript_core_strategy.
fn report_policy_gate_rejects_optional_javascript_core_strategy() {
    let mut report = product_card_report();
    report.features.push(FeatureReport {
        name: "legacy-interaction".to_string(),
        strategy: "optional_javascript".to_string(),
    });

    let err = validate_report_policy(&report).expect_err("optional JS must fail");
    assert!(err.message.contains("optional_javascript"));
}

// Test scenario: report_policy_gate_rejects_binding_missing_from_capability_table.
#[test]
// Test helper: report_policy_gate_rejects_binding_missing_from_capability_table.
fn report_policy_gate_rejects_binding_missing_from_capability_table() {
    let mut report = product_card_report();
    report.evidence.bindings[0].name = "window.eval".to_string();

    let err = validate_report_policy(&report).expect_err("unknown binding must fail");
    assert!(err.message.contains("not in web_api_bindings.v1"));
}

// Test scenario: build_artifact_policy_accepts_product_card_with_wasm_written.
#[test]
// Test helper: build_artifact_policy_accepts_product_card_with_wasm_written.
fn build_artifact_policy_accepts_product_card_with_wasm_written() {
    let mut report = product_card_report();
    report.performance.initial_transfer.wasm_bytes = 1;

    validate_build_artifact_policy(&report, true).expect("artifact policy");
}

// Test scenario: build_artifact_policy_rejects_missing_wasm_for_interactive_report.
#[test]
// Test helper: build_artifact_policy_rejects_missing_wasm_for_interactive_report.
fn build_artifact_policy_rejects_missing_wasm_for_interactive_report() {
    let report = product_card_report();

    let err =
        validate_build_artifact_policy(&report, false).expect_err("missing wasm must fail policy");
    assert!(err
        .message
        .contains("interactive component requires Wasm output"));
}

// Test scenario: build_artifact_policy_rejects_zero_wasm_bytes_for_interactive_report.
#[test]
// Test helper: build_artifact_policy_rejects_zero_wasm_bytes_for_interactive_report.
fn build_artifact_policy_rejects_zero_wasm_bytes_for_interactive_report() {
    let report = product_card_report();

    let err = validate_build_artifact_policy(&report, true).expect_err("zero wasm bytes must fail");
    assert!(err.message.contains("Wasm bytes"));
}

// Test helper: product_card_report.
fn product_card_report() -> wex_compiler::ReportPlan {
    let source = fixture_source("ProductCard.wex");
    let source_file = SourceFile::new("ProductCard.wex", source);
    let program = parse_source(&source_file).expect("parse");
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

    plan_report(ReportInputs {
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
    .expect("report")
}

// Test helper: assert_fixture_diagnostic.
fn assert_fixture_diagnostic(name: &str, code: DiagnosticCode) {
    let source = fixture_source(name);
    let source_file = SourceFile::new(name, source);
    let program = parse_source(&source_file).expect("parse");
    let diagnostic = check_program(&program).expect_err("fixture must fail check");
    assert_eq!(diagnostic.code, code);
}

// Test helper: fixture_source.
fn fixture_source(name: &str) -> String {
    fs::read_to_string(fixture_path(name)).expect("fixture")
}

// Test helper: fixture_path.
fn fixture_path(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("fixtures")
        .join(name)
}

// Test helper: temp_dir.
fn temp_dir(prefix: &str) -> PathBuf {
    let suffix = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .expect("time")
        .as_nanos();
    let dir = std::env::temp_dir().join(format!("{prefix}-{suffix}"));
    fs::create_dir_all(&dir).expect("temp dir");
    dir
}

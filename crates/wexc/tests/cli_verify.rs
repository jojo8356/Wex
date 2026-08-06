#[path = "support/fixtures.rs"]
mod fixtures;
#[path = "support/temp_dir.rs"]
mod temp_dir_support;

use std::{fs, process::Command};

use fixtures::fixture;
use temp_dir_support::temp_dir;

#[test]
// Quality-lint function: verify_command_accepts_built_report_and_strict_dist.
fn verify_command_accepts_built_report_and_strict_dist() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-product-card");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let report_verify = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg(out_dir.join("report.json"))
        .output()
        .expect("run wexc verify");
    assert!(
        report_verify.status.success(),
        "{}",
        String::from_utf8_lossy(&report_verify.stderr)
    );

    let strict_verify = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");
    assert!(
        strict_verify.status.success(),
        "{}",
        String::from_utf8_lossy(&strict_verify.stderr)
    );
}

#[test]
// Quality-lint function: verify_rejects_invalid_report_json.
fn verify_rejects_invalid_report_json() {
    let out_dir = temp_dir("wexc-verify-invalid-report-json");
    fs::write(out_dir.join("report.json"), "{ not-json").expect("write invalid report");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg(out_dir.join("report.json"))
        .output()
        .expect("run wexc verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("report.json"));
    assert!(stderr.contains("invalid JSON"));
}

#[test]
// Quality-lint function: verify_strict_reads_artifact_names_from_report_outputs.
fn verify_strict_reads_artifact_names_from_report_outputs() {
    let fixture = fixture("MultiComponent.wex");
    let out_dir = temp_dir("wexc-verify-minicard");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--component")
        .arg("MiniCard")
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let report = fs::read_to_string(out_dir.join("report.json")).expect("report");
    assert!(report.contains(r#""html":"MiniCard.html""#));
    assert!(!report.contains("ProductCard.html"));

    let strict_verify = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");
    assert!(
        strict_verify.status.success(),
        "{}",
        String::from_utf8_lossy(&strict_verify.stderr)
    );

    fs::remove_file(out_dir.join("MiniCard.patch.json")).expect("remove patch");
    let missing_artifact = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!missing_artifact.status.success());
    let stderr = String::from_utf8(missing_artifact.stderr).expect("stderr utf8");
    assert!(stderr.contains("MiniCard.patch.json"));
    assert!(!stderr.contains("ProductCard.patch.json"));
}

#[test]
// Quality-lint function: verify_strict_rejects_missing_static_seo_title.
fn verify_strict_rejects_missing_static_seo_title() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-missing-static-seo-title");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let html_path = out_dir.join("ProductCard.html");
    let html = fs::read_to_string(&html_path).expect("html");
    let corrupted = html.replace("<title>ProductCard - Wex</title>", "");
    assert_ne!(html, corrupted);
    fs::write(&html_path, corrupted).expect("corrupt html");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("SEO title"));
}

#[test]
// Quality-lint function: verify_strict_rejects_unsafe_report_output_path.
fn verify_strict_rejects_unsafe_report_output_path() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-unsafe-output");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let report_path = out_dir.join("report.json");
    let report = fs::read_to_string(&report_path).expect("report");
    for (safe_fragment, corrupt_fragment, unsafe_output) in [
        (
            r#""html":"ProductCard.html""#,
            r#""html":"../leak.html""#,
            "../leak.html",
        ),
        (
            r#""html":"ProductCard.html""#,
            r#""html":"./ProductCard.html""#,
            "./ProductCard.html",
        ),
        (
            r#""html":"ProductCard.html""#,
            r#""html":"ProductCard.html ""#,
            "ProductCard.html ",
        ),
        (r#""wasm":"ProductCard.wasm""#, r#""wasm":" ""#, " "),
    ] {
        fs::write(
            &report_path,
            report.replace(safe_fragment, corrupt_fragment),
        )
        .expect("corrupt report output");

        let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
            .arg("verify")
            .arg("--strict")
            .arg(&out_dir)
            .output()
            .expect("run wexc verify strict");

        assert!(!output.status.success());
        let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
        assert!(stderr.contains(unsafe_output));
        assert!(stderr.contains("inside the dist directory"));
        assert!(!stderr.contains("is missing"));
    }
}

#[test]
// Quality-lint function: verify_strict_rejects_whitespace_optional_wasm_output_before_semantic_checks.
fn verify_strict_rejects_whitespace_optional_wasm_output_before_semantic_checks() {
    let fixture = fixture("ProductList.wex");
    let out_dir = temp_dir("wexc-verify-static-whitespace-wasm-output");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let report_path = out_dir.join("report.json");
    let report = fs::read_to_string(&report_path).expect("report");
    fs::write(
        &report_path,
        report.replace(r#""wasm":"""#, r#""wasm":" ""#),
    )
    .expect("corrupt report output");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("report output ` `"));
    assert!(stderr.contains("inside the dist directory"));
    assert!(!stderr.contains("wasm_lazy_trigger_events"));
    assert!(!stderr.contains("is missing"));
}

#[test]
// Quality-lint function: verify_strict_rejects_binding_marker_false_positive.
fn verify_strict_rejects_binding_marker_false_positive() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-binding-marker-false-positive");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    fs::write(
        out_dir.join("ProductCard.bindings.json"),
        r#"{"component_name":"ProductCard","bindings":[],"note":"\"name\":\"click.event\" \"approved_by_architecture\":true \"cleanup_required\":true"}"#,
    )
    .expect("corrupt bindings");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("bindings"));
    assert!(stderr.contains("click.event"));
}

#[test]
// Quality-lint function: verify_strict_rejects_inconsistent_wasm_loading_manifest.
fn verify_strict_rejects_inconsistent_wasm_loading_manifest() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-inconsistent-wexload");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let wexload_path = out_dir.join("ProductCard.wexload.json");
    let wexload = fs::read_to_string(&wexload_path).expect("wexload");
    fs::write(
        &wexload_path,
        wexload.replace(
            r#""wasm":"ProductCard.wasm""#,
            r#""wasm":"OtherRuntime.wasm""#,
        ),
    )
    .expect("corrupt wexload");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("wasm_loading_manifest"));
    assert!(stderr.contains("OtherRuntime.wasm"));
    assert!(stderr.contains("ProductCard.wasm"));
}

#[test]
// Quality-lint function: verify_strict_rejects_wasm_loading_manifest_missing_lazy_trigger.
fn verify_strict_rejects_wasm_loading_manifest_missing_lazy_trigger() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-wexload-missing-trigger");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let wexload_path = out_dir.join("ProductCard.wexload.json");
    let wexload = fs::read_to_string(&wexload_path).expect("wexload");
    fs::write(&wexload_path, wexload.replace(r#""pointerdown","#, "")).expect("corrupt wexload");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("trigger_events"));
    assert!(stderr.contains("pointerdown"));
}

#[test]
// Quality-lint function: verify_strict_rejects_runtime_adapter_missing_lazy_listener.
fn verify_strict_rejects_runtime_adapter_missing_lazy_listener() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-runtime-missing-listener");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let runtime_path = out_dir.join("ProductCard.runtime.json");
    let runtime = fs::read_to_string(&runtime_path).expect("runtime adapter");
    fs::write(
        &runtime_path,
        runtime.replace(
            r#""wasm_entrypoint":"ProductCard_onClick_n1""#,
            r#""wasm_entrypoint":"ProductCard_mount""#,
        ),
    )
    .expect("corrupt runtime adapter");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("runtime_adapter"));
    assert!(stderr.contains("lazy click listener"));
}

#[test]
// Quality-lint function: verify_strict_rejects_runtime_adapter_missing_dom_handle_policy.
fn verify_strict_rejects_runtime_adapter_missing_dom_handle_policy() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-runtime-missing-dom-handle-policy");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let runtime_path = out_dir.join("ProductCard.runtime.json");
    let runtime = fs::read_to_string(&runtime_path).expect("runtime adapter");
    fs::write(
        &runtime_path,
        runtime.replace(
            r#""dom_handle_policies":[{"handle_id":"ProductCard_root_handle","render_node_id":17,"browser_surface":"Element","owner":"ComponentInstance","lifetime":"component","opaque":true,"exported":false,"cleanup_binding":"component.unmount"}]"#,
            r#""dom_handle_policies":[]"#,
        ),
    )
    .expect("corrupt runtime adapter");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("runtime_adapter"));
    assert!(stderr.contains("DOM handle policies"));
}

#[test]
// Quality-lint function: verify_strict_rejects_runtime_adapter_compact_missing_dom_handle_policy.
fn verify_strict_rejects_runtime_adapter_compact_missing_dom_handle_policy() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-runtimec-missing-dom-handle-policy");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let runtime_path = out_dir.join("ProductCard.runtimec.json");
    let runtime = fs::read_to_string(&runtime_path).expect("runtime compact adapter");
    fs::write(
        &runtime_path,
        runtime.replace(r#""h":[["ProductCard_root_handle",17]]"#, r#""h":[]"#),
    )
    .expect("corrupt runtime compact adapter");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("runtime_adapter_compact"));
    assert!(stderr.contains("DOM handle policy"));
}

#[test]
// Quality-lint function: verify_strict_rejects_report_dom_handle_policy_mismatch.
fn verify_strict_rejects_report_dom_handle_policy_mismatch() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-report-dom-handle-policy-mismatch");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let report_path = out_dir.join("report.json");
    let report = fs::read_to_string(&report_path).expect("report json");
    let corrupted = report.replace("ProductCard_root_handle", "Report_wrong_root_handle");
    assert_ne!(report, corrupted);
    fs::write(&report_path, corrupted).expect("corrupt report");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("report.json"));
    assert!(stderr.contains("DOM handle policy"));
}

#[test]
// Quality-lint function: verify_strict_rejects_missing_report_dom_handle_policy.
fn verify_strict_rejects_missing_report_dom_handle_policy() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-report-missing-dom-handle-policy");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let report_path = out_dir.join("report.json");
    let report = fs::read_to_string(&report_path).expect("report json");
    let corrupted = report.replace(
        r#""dom_handle_policy":[{"handle_id":"ProductCard_root_handle","render_node_id":17,"owner":"ComponentInstance","lifetime":"component","opaque":true,"exported":false,"cleanup_binding":"component.unmount"}]"#,
        r#""dom_handle_policy":[]"#,
    );
    assert_ne!(report, corrupted);
    fs::write(&report_path, corrupted).expect("corrupt report");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("report.json"));
    assert!(stderr.contains("DOM handle policy"));
}

#[test]
// Quality-lint function: verify_strict_rejects_bindings_dom_handle_policy_mismatch.
fn verify_strict_rejects_bindings_dom_handle_policy_mismatch() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-bindings-dom-handle-policy-mismatch");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let bindings_path = out_dir.join("ProductCard.bindings.json");
    let bindings = fs::read_to_string(&bindings_path).expect("bindings json");
    let corrupted = bindings.replace("ProductCard_root_handle", "Bindings_wrong_root_handle");
    assert_ne!(bindings, corrupted);
    fs::write(&bindings_path, corrupted).expect("corrupt bindings");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("bindings"));
    assert!(stderr.contains("DOM handle policy"));
}

#[test]
// Quality-lint function: verify_strict_rejects_runtime_adapter_compact_dom_handle_policy_mismatch.
fn verify_strict_rejects_runtime_adapter_compact_dom_handle_policy_mismatch() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-runtimec-dom-handle-policy-mismatch");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let runtime_path = out_dir.join("ProductCard.runtimec.json");
    let runtime = fs::read_to_string(&runtime_path).expect("runtime compact adapter");
    let corrupted = runtime.replace(
        r#""h":[["ProductCard_root_handle",17]]"#,
        r#""h":[["Runtimec_wrong_root_handle",17]]"#,
    );
    assert_ne!(runtime, corrupted);
    fs::write(&runtime_path, corrupted).expect("corrupt runtime compact adapter");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("runtime_adapter_compact"));
    assert!(stderr.contains("DOM handle policy"));
}

#[test]
// Quality-lint function: verify_strict_rejects_missing_browser_host_adapter.
fn verify_strict_rejects_missing_browser_host_adapter() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-verify-missing-host-adapter");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    fs::remove_file(out_dir.join("ProductCard.host.js")).expect("remove host adapter");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("ProductCard.host.js"));
}

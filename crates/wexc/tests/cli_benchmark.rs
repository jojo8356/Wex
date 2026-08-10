#[path = "support/benchmark_samples.rs"]
mod benchmark_samples;
#[path = "support/fixtures.rs"]
mod fixtures;
#[path = "support/temp_dir.rs"]
mod temp_dir_support;

use std::{fs, process::Command};

use benchmark_samples::{sample_browser_benchmark_json, sample_browser_benchmark_json_with_traces};
use fixtures::fixture;
use temp_dir_support::temp_dir;

#[test]
// Quality-lint function: benchmark_plan_command_writes_default_suite.
fn benchmark_plan_command_writes_default_suite() {
    let out_dir = temp_dir("wexc-benchmark-plan");
    let out_file = out_dir.join("benchmark-plan.json");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-plan")
        .arg("--out")
        .arg(&out_file)
        .output()
        .expect("run wexc benchmark-plan");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_file.is_file());
    let json = fs::read_to_string(out_file).expect("benchmark plan");
    assert!(json.contains(r#""name":"wex.component-rendering.performance.v1""#));
    assert!(json.contains(r#""manual-html-css""#));
    assert!(json.contains(r#""inp_synthetic_ms""#));
    assert!(json.contains(r#""id":"S7""#));
}

#[test]
// Quality-lint function: benchmark_run_command_writes_artifact_metrics_report.
fn benchmark_run_command_writes_artifact_metrics_report() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-benchmark-run-dist");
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

    let benchmark_file = out_dir.join("benchmark-run.json");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-run")
        .arg("--out")
        .arg(&benchmark_file)
        .arg("--max-initial-transfer-bytes")
        .arg("100000")
        .arg("--max-js-bytes")
        .arg("0")
        .arg("--max-host-adapter-js-bytes")
        .arg("14000")
        .arg("--max-host-boundary-calls")
        .arg("1")
        .arg("--max-patch-ops")
        .arg("1")
        .arg("--max-initial-requests")
        .arg("2")
        .arg("--max-deferred-interactivity-bytes")
        .arg("15000")
        .arg(&out_dir)
        .output()
        .expect("run wexc benchmark-run");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(benchmark_file.is_file());
    let json = fs::read_to_string(&benchmark_file).expect("benchmark report");
    assert!(json.contains(r#""schema_version":"wex.benchmark-run.v1""#));
    assert!(json.contains(r#""component_name":"ProductCard""#));
    assert!(json.contains(r#""js_bytes":0"#));
    assert!(json.contains(r#""host_adapter_js_bytes":"#));
    assert!(json.contains(r#""host_adapter_runtime_json_bytes":"#));
    assert!(json.contains(r#""host_adapter_runtime_compact_bytes":"#));
    assert!(json.contains(r#""host_adapter_patch_json_bytes":"#));
    assert!(json.contains(r#""host_adapter_patch_compact_bytes":"#));
    assert!(json.contains(r#""parser_blocking_script_bytes":0"#));
    assert!(json.contains(r#""wasm_blocks_first_render":false"#));
    assert!(json.contains(r#""initial_transfer_bytes":"#));
    assert!(json.contains(r#""initial_request_count":2"#));
    assert!(json.contains(r#""deferred_interactivity_transfer_bytes":"#));
    assert!(json.contains(r#""deferred_interactivity_request_count":4"#));
    assert!(json.contains(r#""total_application_transfer_bytes":"#));
    assert!(json.contains(r#""total_application_request_count":6"#));
    assert!(json.contains(r#""seo_static_head":true"#));
    assert!(json.contains(r#""seo_social_preview_static":true"#));
    assert!(json.contains(r#""seo_social_preview_image":true"#));
    assert!(json.contains(r#""zero_js_core":true"#));
    assert!(json.contains(r#""wasm_first_interactivity":true"#));
}

#[test]
// Quality-lint function: benchmark_run_command_rejects_host_adapter_js_budget_violation_without_report.
fn benchmark_run_command_rejects_host_adapter_js_budget_violation_without_report() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-benchmark-run-host-adapter-budget-fail");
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

    let benchmark_file = out_dir.join("benchmark-run-host-adapter-budget-fail.json");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-run")
        .arg("--out")
        .arg(&benchmark_file)
        .arg("--max-host-adapter-js-bytes")
        .arg("1")
        .arg(&out_dir)
        .output()
        .expect("run wexc benchmark-run");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("host adapter JS bytes"));
    assert!(!benchmark_file.exists());
}

#[test]
// Quality-lint function: benchmark_run_command_rejects_budget_violation_without_report.
fn benchmark_run_command_rejects_budget_violation_without_report() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-benchmark-run-budget-fail");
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

    let benchmark_file = out_dir.join("benchmark-run-budget-fail.json");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-run")
        .arg("--out")
        .arg(&benchmark_file)
        .arg("--max-initial-transfer-bytes")
        .arg("1")
        .arg(&out_dir)
        .output()
        .expect("run wexc benchmark-run");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("initial transfer"));
    assert!(!benchmark_file.exists());
}

#[test]
// Quality-lint function: benchmark_run_command_rejects_deferred_interactivity_budget_violation_without_report.
fn benchmark_run_command_rejects_deferred_interactivity_budget_violation_without_report() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-benchmark-run-deferred-budget-fail");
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

    let benchmark_file = out_dir.join("benchmark-run-deferred-budget-fail.json");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-run")
        .arg("--out")
        .arg(&benchmark_file)
        .arg("--max-deferred-interactivity-bytes")
        .arg("1")
        .arg(&out_dir)
        .output()
        .expect("run wexc benchmark-run");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("deferred interactivity transfer"));
    assert!(!benchmark_file.exists());
}

#[test]
// Quality-lint function: benchmark_harness_command_writes_browser_harness.
fn benchmark_harness_command_writes_browser_harness() {
    let fixture = fixture("ProductCard.wex");
    let dist_dir = temp_dir("wexc-benchmark-harness-dist");
    let build = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&dist_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");
    assert!(
        build.status.success(),
        "{}",
        String::from_utf8_lossy(&build.stderr)
    );

    let harness_dir = temp_dir("wexc-benchmark-harness");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-harness")
        .arg("--out")
        .arg(&harness_dir)
        .arg("--with-baselines")
        .arg("--with-framework-baselines")
        .arg("--with-runner-script")
        .arg(&dist_dir)
        .output()
        .expect("run wexc benchmark-harness");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(harness_dir.join("index.html").is_file());
    assert!(harness_dir.join("benchmark-harness.json").is_file());
    assert!(harness_dir.join("ProductCard.html").is_file());
    assert!(harness_dir.join("ProductCard.css").is_file());
    assert!(harness_dir.join("ProductCard.wasm").is_file());
    assert!(harness_dir.join("ProductCard.runtime.json").is_file());
    assert!(harness_dir.join("ProductCard.host.js").is_file());
    assert!(harness_dir
        .join("baselines/manual-html-css/index.html")
        .is_file());
    assert!(harness_dir
        .join("baselines/vanilla-js-minimal/index.html")
        .is_file());
    assert!(harness_dir
        .join("baselines/react-hydrated-shell/index.html")
        .is_file());
    assert!(harness_dir
        .join("baselines/svelte-compiled-shell/index.html")
        .is_file());
    assert!(harness_dir.join("collect-browser-metrics.mjs").is_file());
    assert!(harness_dir
        .join("collect-browser-metrics-cdp.mjs")
        .is_file());
    assert!(harness_dir.join("ProductCard.runtimec.json").is_file());

    let html = fs::read_to_string(harness_dir.join("index.html")).expect("harness html");
    assert!(html.contains(r#"data-wex-benchmark-tooling="true""#));
    assert!(html.contains("PerformanceObserver"));
    assert!(html.contains("WebAssembly.instantiateStreaming"));
    assert!(html.contains(r#""pointerdown", "focusin", "click""#));
    assert!(html.contains("window.__WEX_WASM_READY"));
    assert!(html.contains("window.__WEX_WASM_EXPORTS = wasmExports"));
    assert!(html.contains("window.__WEX_WASM_MEMORY = wasmExports && wasmExports.memory"));
    assert!(html.contains("wasmExports"));
    assert!(html.contains("host_adapter_lazy_trigger"));
    assert!(html.contains("loadHostAdapter(trigger)"));
    assert!(!html.contains("requestIdleCallback"));
    assert!(html.contains("application_js: false"));
    assert!(!html.contains(r#"<script src="./ProductCard.host.js""#));
    assert!(html.contains(r#"script.src = "./ProductCard.host.js";"#));
    assert!(!html.contains("loadDeferredCss"));
    assert!(!html.contains("ProductCard.deferred.css"));

    let host = fs::read_to_string(harness_dir.join("ProductCard.host.js")).expect("host adapter");
    assert!(host.contains("@wex-browser-host-adapter"));
    assert!(host.contains("core_js_required: false"));

    let manifest =
        fs::read_to_string(harness_dir.join("benchmark-harness.json")).expect("harness manifest");
    assert!(manifest.contains(r#""schema_version":"wex.benchmark-harness.v1""#));
    assert!(manifest.contains(r#""tooling_js":true"#));
    assert!(manifest.contains(r#""application_js":false"#));
    assert!(manifest.contains(r#""host_adapter_js":true"#));
    assert!(manifest.contains(r#""host_adapter_loading":"defer_until_interactive""#));
    assert!(manifest.contains(r#""name":"manual-html-css""#));
    assert!(manifest.contains(r#""name":"vanilla-js-minimal""#));
    assert!(manifest.contains(r#""name":"react-hydrated-shell""#));
    assert!(manifest.contains(r#""framework":"react""#));
    assert!(manifest.contains(r#""name":"svelte-compiled-shell""#));
    assert!(manifest.contains(r#""framework":"svelte""#));
    assert!(manifest.contains(r#""kind":"playwright""#));
    assert!(manifest.contains(r#""entrypoint":"collect-browser-metrics.mjs""#));
    assert!(manifest.contains(r#""fallback_runner":{"kind":"chromium-cdp""#));
    assert!(manifest.contains(r#""entrypoint":"collect-browser-metrics-cdp.mjs""#));
    assert!(manifest.contains(r#""npm_dependencies":[]"#));
    assert!(manifest.contains(r#""runtime_adapter":"ProductCard.runtime.json""#));
    assert!(manifest.contains(r#""runtime_adapter_compact":"ProductCard.runtimec.json""#));
    assert!(manifest.contains(r#""browser_host_adapter":"ProductCard.host.js""#));

    let manual = fs::read_to_string(harness_dir.join("baselines/manual-html-css/index.html"))
        .expect("manual baseline");
    assert!(manual.contains(r#"content="manual-html-css""#));
    assert!(!manual.contains("<script"));

    let vanilla = fs::read_to_string(harness_dir.join("baselines/vanilla-js-minimal/index.html"))
        .expect("vanilla baseline");
    assert!(vanilla.contains(r#"content="vanilla-js-minimal""#));
    assert!(vanilla.contains(r#"data-baseline-application-js="true""#));
    assert!(vanilla.contains("addEventListener"));

    let react = fs::read_to_string(harness_dir.join("baselines/react-hydrated-shell/index.html"))
        .expect("react baseline");
    assert!(react.contains(r#"content="react-hydrated-shell""#));
    assert!(react.contains(r#"data-framework-baseline="react""#));
    assert!(react.contains("hydrateRoot"));
    assert!(react.contains("https://esm.sh/react@18.3.1"));

    let svelte = fs::read_to_string(harness_dir.join("baselines/svelte-compiled-shell/index.html"))
        .expect("svelte baseline");
    assert!(svelte.contains(r#"content="svelte-compiled-shell""#));
    assert!(svelte.contains(r#"data-framework-baseline="svelte""#));
    assert!(svelte.contains("ProductCardCompiledShell"));
    assert!(svelte.contains("$destroy"));

    let runner =
        fs::read_to_string(harness_dir.join("collect-browser-metrics.mjs")).expect("runner script");
    assert!(runner.contains(r#"await import("playwright")"#));
    assert!(runner.contains("application/wasm"));
    assert!(runner.contains("button.dispatchEvent(new PointerEvent(\"pointerdown\""));
    assert!(runner.contains("window.__WEX_WASM_READY"));
    assert!(runner.contains("__WEX_PRE_INTERACTION_RESOURCE_NAMES"));
    assert!(runner.contains("process.argv.indexOf(\"--runs\")"));
    assert!(runner.contains("process.argv.indexOf(\"--trace-dir\")"));
    assert!(runner.contains("Tracing.start"));
    assert!(runner.contains("Tracing.end"));
    assert!(runner.contains("trace_file"));
    assert!(runner.contains("run_count: runCount"));
    assert!(runner.contains("summary"));
    assert!(runner.contains("median"));
    assert!(runner.contains("p95"));
    assert!(runner.contains("application_transfer_estimate_bytes"));
    assert!(runner.contains("benchmark_tooling_total_bytes"));
    assert!(runner.contains("critical_transfer_size_bytes"));
    assert!(runner.contains("application_critical_transfer_estimate_bytes"));
    assert!(runner.contains("benchmark_tooling_inline_script_bytes"));
    assert!(runner.contains("critical_request_count"));
    assert!(runner.contains("post_fcp_transfer_size_bytes"));
    assert!(runner.contains("total_blocking_time_ms"));
    assert!(runner.contains("synthetic_interaction_latency_ms"));
    assert!(runner.contains("wex.browser-benchmark-run.v1"));
    assert!(runner.contains("Playwright is required for browser metrics"));

    let cdp_runner = fs::read_to_string(harness_dir.join("collect-browser-metrics-cdp.mjs"))
        .expect("cdp runner script");
    assert!(cdp_runner.contains("WEX_CHROMIUM"));
    assert!(cdp_runner.contains("--remote-debugging-port=0"));
    assert!(cdp_runner.contains("Chromium/Chrome is required for CDP fallback"));
    assert!(cdp_runner.contains("Runtime.evaluate"));
    assert!(cdp_runner.contains("host_adapter_lazy_trigger"));
    assert!(cdp_runner.contains("wex.browser-benchmark-run.v1"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_accepts_browser_runner_output.
fn benchmark_browser_verify_accepts_browser_runner_output() {
    let out_dir = temp_dir("wexc-browser-benchmark-verify-pass");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-fcp-ms")
        .arg("100")
        .arg("--max-lcp-ms")
        .arg("150")
        .arg("--max-cls")
        .arg("0.1")
        .arg("--max-long-tasks")
        .arg("0")
        .arg("--max-total-blocking-ms")
        .arg("1")
        .arg("--max-interaction-latency-ms")
        .arg("20")
        .arg("--max-p95-fcp-ms")
        .arg("100")
        .arg("--max-p95-total-blocking-ms")
        .arg("1")
        .arg("--max-p95-interaction-latency-ms")
        .arg("20")
        .arg("--max-wasm-instantiate-ms")
        .arg("50")
        .arg("--require-wasm-lazy-trigger")
        .arg("pointerdown")
        .arg("--max-host-adapter-download-ms")
        .arg("20")
        .arg("--require-host-adapter-lazy-trigger")
        .arg("pointerdown")
        .arg("--require-host-adapter-dom-patch-applied")
        .arg("--max-transfer-bytes")
        .arg("2000")
        .arg("--max-application-transfer-bytes")
        .arg("1200")
        .arg("--max-requests")
        .arg("4")
        .arg("--max-critical-transfer-bytes")
        .arg("1000")
        .arg("--max-application-critical-transfer-bytes")
        .arg("1000")
        .arg("--max-critical-requests")
        .arg("2")
        .arg("--max-fcp-ratio-to")
        .arg("vanilla-js-minimal:1.2")
        .arg("--max-transfer-ratio-to")
        .arg("vanilla-js-minimal:1.5")
        .arg("--max-application-transfer-ratio-to")
        .arg("vanilla-js-minimal:1.3")
        .arg("--max-application-critical-transfer-ratio-to")
        .arg("vanilla-js-minimal:0.8")
        .arg("--max-requests-ratio-to")
        .arg("vanilla-js-minimal:2.0")
        .arg("--max-navigation-ratio-to")
        .arg("vanilla-js-minimal:1.4")
        .arg("--require-baseline")
        .arg("manual-html-css")
        .arg("--require-baseline")
        .arg("vanilla-js-minimal")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_critical_transfer_budget_violation.
fn benchmark_browser_verify_rejects_browser_critical_transfer_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-critical-transfer-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-critical-transfer-bytes")
        .arg("100")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("critical transfer"));
    assert!(stderr.contains("exceeded"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_application_transfer_budget_violation.
fn benchmark_browser_verify_rejects_browser_application_transfer_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-app-transfer-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-application-transfer-bytes")
        .arg("100")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("application transfer"));
    assert!(stderr.contains("exceeded"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_wasm_lazy_trigger_violation.
fn benchmark_browser_verify_rejects_browser_wasm_lazy_trigger_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-wasm-lazy-trigger-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--require-wasm-lazy-trigger")
        .arg("click")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("Wasm lazy trigger"));
    assert!(stderr.contains("pointerdown"));
    assert!(stderr.contains("click"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_host_adapter_lazy_trigger_violation.
fn benchmark_browser_verify_rejects_browser_host_adapter_lazy_trigger_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-host-adapter-trigger-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--require-host-adapter-lazy-trigger")
        .arg("click")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("host adapter lazy trigger"));
    assert!(stderr.contains("pointerdown"));
    assert!(stderr.contains("click"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_host_adapter_download_budget_violation.
fn benchmark_browser_verify_rejects_browser_host_adapter_download_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-host-adapter-download-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-host-adapter-download-ms")
        .arg("1")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("host adapter download"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_missing_host_adapter_dom_patch.
fn benchmark_browser_verify_rejects_missing_host_adapter_dom_patch() {
    let out_dir = temp_dir("wexc-browser-benchmark-host-adapter-dom-patch-fail");
    let result_file = out_dir.join("browser-run.json");
    let json = sample_browser_benchmark_json().replace(
        r#""host_adapter_dom_patch_applied": true"#,
        r#""host_adapter_dom_patch_applied": false"#,
    );
    fs::write(&result_file, json).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--require-host-adapter-dom-patch-applied")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("host adapter DOM patch"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_application_critical_transfer_budget_violation.
fn benchmark_browser_verify_rejects_browser_application_critical_transfer_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-app-critical-transfer-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-application-critical-transfer-bytes")
        .arg("100")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("application critical transfer"));
    assert!(stderr.contains("exceeded"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_application_transfer_ratio_budget_violation.
fn benchmark_browser_verify_rejects_browser_application_transfer_ratio_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-app-transfer-ratio-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-application-transfer-ratio-to")
        .arg("vanilla-js-minimal:1.0")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("application transfer ratio"));
    assert!(stderr.contains("vanilla-js-minimal"));
    assert!(stderr.contains("exceeded"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_application_critical_transfer_ratio_budget_violation.
fn benchmark_browser_verify_rejects_browser_application_critical_transfer_ratio_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-app-critical-transfer-ratio-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-application-critical-transfer-ratio-to")
        .arg("manual-html-css:0.5")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("application critical transfer ratio"));
    assert!(stderr.contains("manual-html-css"));
    assert!(stderr.contains("exceeded"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_budget_violation.
fn benchmark_browser_verify_rejects_browser_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-verify-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-fcp-ms")
        .arg("1")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("FCP"));
    assert!(stderr.contains("exceeded"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_interaction_budget_violation.
fn benchmark_browser_verify_rejects_browser_interaction_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-interaction-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-interaction-latency-ms")
        .arg("1")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("synthetic interaction latency"));
    assert!(stderr.contains("exceeded"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_p95_budget_violation.
fn benchmark_browser_verify_rejects_browser_p95_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-p95-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-p95-interaction-latency-ms")
        .arg("1")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("p95 synthetic interaction latency"));
    assert!(stderr.contains("exceeded"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_accepts_min_runs_and_required_traces.
fn benchmark_browser_verify_accepts_min_runs_and_required_traces() {
    let out_dir = temp_dir("wexc-browser-benchmark-traces-pass");
    let trace_dir = out_dir.join("traces");
    fs::create_dir_all(&trace_dir).expect("trace dir");
    for name in [
        "wex-run-1.trace.json",
        "manual-run-1.trace.json",
        "vanilla-run-1.trace.json",
    ] {
        fs::write(trace_dir.join(name), r#"{"traceEvents":[]}"#).expect("write trace");
    }
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json_with_traces())
        .expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--min-runs")
        .arg("1")
        .arg("--require-traces")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_min_runs_violation.
fn benchmark_browser_verify_rejects_min_runs_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-min-runs-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json_with_traces())
        .expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--min-runs")
        .arg("2")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("run_count 1"));
    assert!(stderr.contains("below required minimum 2"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_missing_required_trace_file.
fn benchmark_browser_verify_rejects_missing_required_trace_file() {
    let out_dir = temp_dir("wexc-browser-benchmark-traces-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json_with_traces())
        .expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--require-traces")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("trace file"));
    assert!(stderr.contains("does not exist"));
}

#[test]
// Quality-lint function: benchmark_browser_verify_rejects_browser_ratio_budget_violation.
fn benchmark_browser_verify_rejects_browser_ratio_budget_violation() {
    let out_dir = temp_dir("wexc-browser-benchmark-ratio-fail");
    let result_file = out_dir.join("browser-run.json");
    fs::write(&result_file, sample_browser_benchmark_json()).expect("write browser benchmark");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-browser-verify")
        .arg("--max-transfer-ratio-to")
        .arg("vanilla-js-minimal:1.0")
        .arg(&result_file)
        .output()
        .expect("run wexc benchmark-browser-verify");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("transfer ratio"));
    assert!(stderr.contains("vanilla-js-minimal"));
    assert!(stderr.contains("exceeded"));
}

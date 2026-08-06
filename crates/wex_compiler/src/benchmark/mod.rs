#[derive(Debug, Clone, PartialEq, Eq)]
/// Benchmark suite definition emitted by the compiler tooling.
pub struct BenchmarkSuitePlan {
    pub name: String,
    pub baselines: Vec<String>,
    pub metrics: Vec<String>,
    pub scenarios: Vec<BenchmarkScenarioPlan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Single benchmark scenario tracked in the suite.
pub struct BenchmarkScenarioPlan {
    pub id: String,
    pub description: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Machine-readable benchmark report for one compiled component output.
pub struct BenchmarkRunReport {
    pub schema_version: String,
    pub suite_name: String,
    pub component_name: String,
    pub source_report: String,
    pub dist_dir: String,
    pub metrics: BenchmarkRunMetrics,
    pub verdict: BenchmarkRunVerdict,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// Transfer, loading, runtime, and SEO measurements captured by a benchmark run.
pub struct BenchmarkRunMetrics {
    pub html_bytes: u64,
    pub css_bytes: u64,
    pub critical_css_bytes: u64,
    pub deferred_css_bytes: u64,
    pub wasm_bytes: u64,
    pub js_bytes: u64,
    pub host_adapter_js_bytes: u64,
    pub host_adapter_runtime_json_bytes: u64,
    pub host_adapter_runtime_compact_bytes: u64,
    pub host_adapter_patch_json_bytes: u64,
    pub host_adapter_patch_compact_bytes: u64,
    pub initial_transfer_bytes: u64,
    pub initial_request_count: u32,
    pub deferred_interactivity_transfer_bytes: u64,
    pub deferred_interactivity_request_count: u32,
    pub total_application_transfer_bytes: u64,
    pub total_application_request_count: u32,
    pub parser_blocking_script_bytes: u64,
    pub wasm_blocks_first_render: bool,
    pub event_listener_count: u32,
    pub host_boundary_call_sites: u32,
    pub patch_ops_max_per_interaction: u32,
    pub seo_static_head: bool,
    pub seo_social_preview_static: bool,
    pub seo_social_preview_image: bool,
}

#[derive(Debug, Clone, PartialEq, Eq)]
/// High-level benchmark verdict derived from measured metrics.
pub struct BenchmarkRunVerdict {
    pub loading_grade: String,
    pub runtime_grade: String,
    pub zero_js_core: bool,
    pub wasm_first_interactivity: bool,
}

/// Builds the default Wex performance benchmark suite.
pub fn plan_default_benchmark_suite() -> BenchmarkSuitePlan {
    BenchmarkSuitePlan {
        name: "wex.component-rendering.performance.v1".to_string(),
        baselines: vec![
            "manual-html-css".to_string(),
            "wex-static".to_string(),
            "wex-wasm-island".to_string(),
            "vanilla-js-minimal".to_string(),
            "react-hydrated".to_string(),
            "svelte-compiled".to_string(),
        ],
        metrics: vec![
            "ttfb_ms".to_string(),
            "fcp_ms".to_string(),
            "lcp_ms".to_string(),
            "cls".to_string(),
            "inp_synthetic_ms".to_string(),
            "total_blocking_time_ms".to_string(),
            "long_task_count".to_string(),
            "js_parse_compile_execute_ms".to_string(),
            "wasm_download_compile_instantiate_ms".to_string(),
            "dom_node_count".to_string(),
            "event_listener_count".to_string(),
            "initial_request_count".to_string(),
            "initial_transfer_bytes".to_string(),
            "host_adapter_js_bytes".to_string(),
            "host_adapter_runtime_json_bytes".to_string(),
            "host_adapter_runtime_compact_bytes".to_string(),
            "host_adapter_patch_json_bytes".to_string(),
            "host_adapter_patch_compact_bytes".to_string(),
            "deferred_interactivity_transfer_bytes".to_string(),
            "total_application_transfer_bytes".to_string(),
            "seo_static_head".to_string(),
            "seo_social_preview_static".to_string(),
        ],
        scenarios: vec![
            scenario("S1", "render ProductCard above the fold"),
            scenario("S2", "click Add to cart immediately after first paint"),
            scenario("S3", "render 50 ProductCards"),
            scenario("S4", "update stock and price for 50 cards"),
            scenario("S5", "unmount and remount a ProductCard list"),
            scenario("S6", "load a route with zero interactivity"),
            scenario("S7", "load a route with one below-fold Wasm island"),
        ],
    }
}

// Creates a scenario entry while keeping suite construction compact.
fn scenario(id: &str, description: &str) -> BenchmarkScenarioPlan {
    BenchmarkScenarioPlan {
        id: id.to_string(),
        description: description.to_string(),
    }
}

/// Emits a benchmark run report as stable JSON for CLI and CI gates.
pub fn emit_benchmark_run_json(report: &BenchmarkRunReport) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "schema_version", &report.schema_version);
    comma(&mut json);
    field_str(&mut json, "suite_name", &report.suite_name);
    comma(&mut json);
    field_str(&mut json, "component_name", &report.component_name);
    comma(&mut json);
    field_str(&mut json, "source_report", &report.source_report);
    comma(&mut json);
    field_str(&mut json, "dist_dir", &report.dist_dir);
    comma(&mut json);
    emit_benchmark_run_metrics(&mut json, &report.metrics);
    comma(&mut json);
    emit_benchmark_run_verdict(&mut json, &report.verdict);
    json.push('}');
    json
}

/// Emits a benchmark suite plan as stable JSON for harness generation.
pub fn emit_benchmark_suite_json(plan: &BenchmarkSuitePlan) -> String {
    let mut json = String::new();
    json.push('{');
    field_str(&mut json, "name", &plan.name);
    comma(&mut json);
    field_str_array(&mut json, "baselines", &plan.baselines);
    comma(&mut json);
    field_str_array(&mut json, "metrics", &plan.metrics);
    comma(&mut json);
    json.push_str(r#""scenarios":["#);
    for (index, scenario) in plan.scenarios.iter().enumerate() {
        if index > 0 {
            comma(&mut json);
        }
        json.push('{');
        field_str(&mut json, "id", &scenario.id);
        comma(&mut json);
        field_str(&mut json, "description", &scenario.description);
        json.push('}');
    }
    json.push_str("]}");
    json
}

// Emits numeric benchmark metrics in a stable field order.
fn emit_benchmark_run_metrics(json: &mut String, metrics: &BenchmarkRunMetrics) {
    json.push_str(r#""metrics":{"#);
    field_u64(json, "html_bytes", metrics.html_bytes);
    comma(json);
    field_u64(json, "css_bytes", metrics.css_bytes);
    comma(json);
    field_u64(json, "critical_css_bytes", metrics.critical_css_bytes);
    comma(json);
    field_u64(json, "deferred_css_bytes", metrics.deferred_css_bytes);
    comma(json);
    field_u64(json, "wasm_bytes", metrics.wasm_bytes);
    comma(json);
    field_u64(json, "js_bytes", metrics.js_bytes);
    comma(json);
    field_u64(json, "host_adapter_js_bytes", metrics.host_adapter_js_bytes);
    comma(json);
    field_u64(
        json,
        "host_adapter_runtime_json_bytes",
        metrics.host_adapter_runtime_json_bytes,
    );
    comma(json);
    field_u64(
        json,
        "host_adapter_runtime_compact_bytes",
        metrics.host_adapter_runtime_compact_bytes,
    );
    comma(json);
    field_u64(
        json,
        "host_adapter_patch_json_bytes",
        metrics.host_adapter_patch_json_bytes,
    );
    comma(json);
    field_u64(
        json,
        "host_adapter_patch_compact_bytes",
        metrics.host_adapter_patch_compact_bytes,
    );
    comma(json);
    field_u64(
        json,
        "initial_transfer_bytes",
        metrics.initial_transfer_bytes,
    );
    comma(json);
    field_u32(json, "initial_request_count", metrics.initial_request_count);
    comma(json);
    field_u64(
        json,
        "deferred_interactivity_transfer_bytes",
        metrics.deferred_interactivity_transfer_bytes,
    );
    comma(json);
    field_u32(
        json,
        "deferred_interactivity_request_count",
        metrics.deferred_interactivity_request_count,
    );
    comma(json);
    field_u64(
        json,
        "total_application_transfer_bytes",
        metrics.total_application_transfer_bytes,
    );
    comma(json);
    field_u32(
        json,
        "total_application_request_count",
        metrics.total_application_request_count,
    );
    comma(json);
    field_u64(
        json,
        "parser_blocking_script_bytes",
        metrics.parser_blocking_script_bytes,
    );
    comma(json);
    field_bool(
        json,
        "wasm_blocks_first_render",
        metrics.wasm_blocks_first_render,
    );
    comma(json);
    field_u32(json, "event_listener_count", metrics.event_listener_count);
    comma(json);
    field_u32(
        json,
        "host_boundary_call_sites",
        metrics.host_boundary_call_sites,
    );
    comma(json);
    field_u32(
        json,
        "patch_ops_max_per_interaction",
        metrics.patch_ops_max_per_interaction,
    );
    comma(json);
    field_bool(json, "seo_static_head", metrics.seo_static_head);
    comma(json);
    field_bool(
        json,
        "seo_social_preview_static",
        metrics.seo_social_preview_static,
    );
    comma(json);
    field_bool(
        json,
        "seo_social_preview_image",
        metrics.seo_social_preview_image,
    );
    json.push('}');
}

// Emits the derived benchmark verdict in a stable field order.
fn emit_benchmark_run_verdict(json: &mut String, verdict: &BenchmarkRunVerdict) {
    json.push_str(r#""verdict":{"#);
    field_str(json, "loading_grade", &verdict.loading_grade);
    comma(json);
    field_str(json, "runtime_grade", &verdict.runtime_grade);
    comma(json);
    field_bool(json, "zero_js_core", verdict.zero_js_core);
    comma(json);
    field_bool(
        json,
        "wasm_first_interactivity",
        verdict.wasm_first_interactivity,
    );
    json.push('}');
}

// Emits an array of strings for suite metadata fields.
fn field_str_array(json: &mut String, name: &str, values: &[String]) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":["#);
    for (index, value) in values.iter().enumerate() {
        if index > 0 {
            comma(json);
        }
        string_value(json, value);
    }
    json.push(']');
}

// Emits a JSON string field for hand-written report serialization.
fn field_str(json: &mut String, name: &str, value: &str) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    string_value(json, value);
}

// Emits a JSON u64 field for byte and duration metrics.
fn field_u64(json: &mut String, name: &str, value: u64) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(&value.to_string());
}

// Emits a JSON u32 field for count metrics.
fn field_u32(json: &mut String, name: &str, value: u32) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(&value.to_string());
}

// Emits a JSON boolean field for gate evidence.
fn field_bool(json: &mut String, name: &str, value: bool) {
    json.push('"');
    json.push_str(name);
    json.push_str(r#"":"#);
    json.push_str(if value { "true" } else { "false" });
}

// Escapes JSON string content without adding serde to this output path.
fn string_value(json: &mut String, value: &str) {
    json.push('"');
    for ch in value.chars() {
        match ch {
            '"' => json.push_str("\\\""),
            '\\' => json.push_str("\\\\"),
            '\n' => json.push_str("\\n"),
            '\r' => json.push_str("\\r"),
            '\t' => json.push_str("\\t"),
            _ => json.push(ch),
        }
    }
    json.push('"');
}

// Keeps comma placement explicit in hand-written JSON output.
fn comma(json: &mut String) {
    json.push(',');
}

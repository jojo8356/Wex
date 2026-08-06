use std::{fs, path::Path};

use serde_json::Value;
use wex_compiler::{
    emit_benchmark_run_json, emit_benchmark_suite_json, plan_default_benchmark_suite,
    BenchmarkRunMetrics, BenchmarkRunReport, BenchmarkRunVerdict, OutputReport,
};

use super::{
    artifact_path::validate_artifact_output, bool_at_path, extract_outputs_from_report,
    optional_string_at_path, parse_json_artifact, parse_u32_flag, parse_u64_flag,
    report_verify::verify_report_json, required_outputs, string_at_path, u32_at_path, u64_at_path,
};

// Quality-lint function: run_benchmark_plan.
pub(super) fn run_benchmark_plan(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc benchmark-plan --out <file>";
    let mut out_path = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                out_path = Some(Path::new(value).to_path_buf());
                index += 2;
            }
            _ => return Err(usage.to_string()),
        }
    }

    let out_path = out_path.ok_or_else(|| usage.to_string())?;
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Cannot create benchmark output directory: {err}"))?;
    }
    fs::write(
        &out_path,
        emit_benchmark_suite_json(&plan_default_benchmark_suite()),
    )
    .map_err(|err| format!("Cannot write benchmark plan output: {err}"))?;

    println!(
        "Wrote benchmark plan -> {}",
        out_path.canonicalize().unwrap_or(out_path).display()
    );
    Ok(())
}

// Quality-lint function: run_benchmark_run.
pub(super) fn run_benchmark_run(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc benchmark-run --out <file> [--max-initial-transfer-bytes <N>] [--max-js-bytes <N>] [--max-host-adapter-js-bytes <N>] [--max-host-boundary-calls <N>] [--max-patch-ops <N>] [--max-initial-requests <N>] [--max-deferred-interactivity-bytes <N>] <dist-dir>";
    let mut out_path = None;
    let mut dist_dir = None;
    let mut budgets = BenchmarkRunBudgetArgs::default();
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                out_path = Some(Path::new(value).to_path_buf());
                index += 2;
            }
            "--max-initial-transfer-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_initial_transfer_bytes =
                    Some(parse_u64_flag("--max-initial-transfer-bytes", value)?);
                index += 2;
            }
            "--max-js-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_js_bytes = Some(parse_u64_flag("--max-js-bytes", value)?);
                index += 2;
            }
            "--max-host-adapter-js-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_host_adapter_js_bytes =
                    Some(parse_u64_flag("--max-host-adapter-js-bytes", value)?);
                index += 2;
            }
            "--max-host-boundary-calls" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_host_boundary_calls =
                    Some(parse_u32_flag("--max-host-boundary-calls", value)?);
                index += 2;
            }
            "--max-patch-ops" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_patch_ops = Some(parse_u32_flag("--max-patch-ops", value)?);
                index += 2;
            }
            "--max-initial-requests" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_initial_requests =
                    Some(parse_u32_flag("--max-initial-requests", value)?);
                index += 2;
            }
            "--max-deferred-interactivity-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_deferred_interactivity_bytes =
                    Some(parse_u64_flag("--max-deferred-interactivity-bytes", value)?);
                index += 2;
            }
            value if value.starts_with("--") => return Err(usage.to_string()),
            value => {
                if dist_dir.is_some() {
                    return Err(usage.to_string());
                }
                dist_dir = Some(Path::new(value).to_path_buf());
                index += 1;
            }
        }
    }

    let out_path = out_path.ok_or_else(|| usage.to_string())?;
    let dist_dir = dist_dir.ok_or_else(|| usage.to_string())?;
    let report_path = dist_dir.join("report.json");
    let report_text = fs::read_to_string(&report_path)
        .map_err(|err| format!("Cannot read report `{}`: {err}", report_path.display()))?;
    let report_json = parse_json_artifact(&report_text, "report.json")?;
    let outputs = extract_outputs_from_report(&report_json)?;
    let required_outputs = required_outputs(&outputs);
    for output in &required_outputs {
        validate_artifact_output(output, "benchmark report")?;
    }
    verify_report_json(&report_json)?;

    let benchmark = plan_benchmark_run_report(&dist_dir, &report_path, &report_json, &outputs)?;
    validate_benchmark_run_budgets(&benchmark, &budgets)?;
    if let Some(parent) = out_path.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Cannot create benchmark output directory: {err}"))?;
    }
    fs::write(&out_path, emit_benchmark_run_json(&benchmark))
        .map_err(|err| format!("Cannot write benchmark run output: {err}"))?;

    println!(
        "Wrote benchmark run -> {}",
        out_path.canonicalize().unwrap_or(out_path).display()
    );
    Ok(())
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
// Quality-lint struct: BenchmarkRunBudgetArgs.
struct BenchmarkRunBudgetArgs {
    max_initial_transfer_bytes: Option<u64>,
    max_js_bytes: Option<u64>,
    max_host_adapter_js_bytes: Option<u64>,
    max_host_boundary_calls: Option<u32>,
    max_patch_ops: Option<u32>,
    max_initial_requests: Option<u32>,
    max_deferred_interactivity_bytes: Option<u64>,
}

// Quality-lint function: plan_benchmark_run_report.
fn plan_benchmark_run_report(
    dist_dir: &Path,
    report_path: &Path,
    report: &Value,
    outputs: &OutputReport,
) -> Result<BenchmarkRunReport, String> {
    let metrics = BenchmarkRunMetrics {
        html_bytes: artifact_len(dist_dir, &outputs.html)?,
        css_bytes: artifact_len(dist_dir, &outputs.css)?,
        critical_css_bytes: u64_at_path(
            report,
            "report.json",
            &["performance", "initial_transfer", "critical_css_bytes"],
        )?,
        deferred_css_bytes: artifact_len(dist_dir, &outputs.deferred_css)?,
        wasm_bytes: artifact_len(dist_dir, &outputs.wasm)?,
        js_bytes: u64_at_path(
            report,
            "report.json",
            &["performance", "initial_transfer", "js_bytes"],
        )?,
        host_adapter_js_bytes: artifact_len(dist_dir, &outputs.browser_host_adapter)?,
        host_adapter_runtime_json_bytes: artifact_len(dist_dir, &outputs.runtime_adapter)?,
        host_adapter_runtime_compact_bytes: artifact_len(
            dist_dir,
            &outputs.runtime_adapter_compact,
        )?,
        host_adapter_patch_json_bytes: artifact_len(dist_dir, &outputs.patch_plan)?,
        host_adapter_patch_compact_bytes: artifact_len(dist_dir, &outputs.patch_buffer_compact)?,
        initial_transfer_bytes: 0,
        initial_request_count: 0,
        deferred_interactivity_transfer_bytes: 0,
        deferred_interactivity_request_count: 0,
        total_application_transfer_bytes: 0,
        total_application_request_count: 0,
        parser_blocking_script_bytes: u64_at_path(
            report,
            "report.json",
            &["performance", "loading", "parser_blocking_script_bytes"],
        )?,
        wasm_blocks_first_render: bool_at_path(
            report,
            "report.json",
            &["performance", "loading", "wasm_blocks_first_render"],
        )?,
        event_listener_count: u32_at_path(
            report,
            "report.json",
            &["performance", "runtime", "event_listener_count"],
        )?,
        host_boundary_call_sites: u32_at_path(
            report,
            "report.json",
            &["performance", "runtime", "host_boundary_call_sites"],
        )?,
        patch_ops_max_per_interaction: u32_at_path(
            report,
            "report.json",
            &["performance", "runtime", "patch_ops_max_per_interaction"],
        )?,
        seo_static_head: bool_at_path(report, "report.json", &["seo", "head_static"])?,
        seo_social_preview_static: bool_at_path(
            report,
            "report.json",
            &["seo", "social_preview_static"],
        )?,
        seo_social_preview_image: optional_string_at_path(
            report,
            "report.json",
            &["seo", "image"],
        )?
        .is_some(),
    };
    let wasm_initial_bytes = if metrics.wasm_blocks_first_render {
        metrics.wasm_bytes
    } else {
        0
    };
    let wasm_deferred_bytes = if metrics.wasm_blocks_first_render {
        0
    } else {
        metrics.wasm_bytes
    };
    let initial_transfer_bytes = metrics.html_bytes + metrics.css_bytes + wasm_initial_bytes;
    let initial_request_count = [metrics.html_bytes, metrics.css_bytes, wasm_initial_bytes]
        .into_iter()
        .filter(|bytes| *bytes > 0)
        .count() as u32;
    let has_deferred_runtime = metrics.host_adapter_js_bytes > 0 || wasm_deferred_bytes > 0;
    let deferred_interactivity_transfer_bytes = if has_deferred_runtime {
        metrics.deferred_css_bytes
            + metrics.host_adapter_js_bytes
            + metrics.host_adapter_runtime_compact_bytes
            + metrics.host_adapter_patch_compact_bytes
            + wasm_deferred_bytes
    } else {
        0
    };
    let deferred_interactivity_request_count = if has_deferred_runtime {
        [
            metrics.deferred_css_bytes,
            metrics.host_adapter_js_bytes,
            metrics.host_adapter_runtime_compact_bytes,
            metrics.host_adapter_patch_compact_bytes,
            wasm_deferred_bytes,
        ]
        .into_iter()
        .filter(|bytes| *bytes > 0)
        .count() as u32
    } else {
        0
    };
    let total_application_transfer_bytes =
        initial_transfer_bytes + deferred_interactivity_transfer_bytes;
    let total_application_request_count =
        initial_request_count + deferred_interactivity_request_count;
    let metrics = BenchmarkRunMetrics {
        initial_transfer_bytes,
        initial_request_count,
        deferred_interactivity_transfer_bytes,
        deferred_interactivity_request_count,
        total_application_transfer_bytes,
        total_application_request_count,
        ..metrics
    };

    let zero_js_core = metrics.js_bytes == 0 && metrics.parser_blocking_script_bytes == 0;
    let wasm_first_interactivity = metrics.wasm_bytes > 0 && !metrics.wasm_blocks_first_render;
    let loading_grade = if zero_js_core && !metrics.wasm_blocks_first_render {
        "pass"
    } else {
        "fail"
    };
    let runtime_grade =
        if metrics.host_boundary_call_sites <= 1 && metrics.patch_ops_max_per_interaction <= 1 {
            "pass"
        } else {
            "review"
        };

    Ok(BenchmarkRunReport {
        schema_version: "wex.benchmark-run.v1".to_string(),
        suite_name: plan_default_benchmark_suite().name,
        component_name: string_at_path(report, "report.json", &["component", "name"])?,
        source_report: report_path.display().to_string(),
        dist_dir: dist_dir.display().to_string(),
        metrics,
        verdict: BenchmarkRunVerdict {
            loading_grade: loading_grade.to_string(),
            runtime_grade: runtime_grade.to_string(),
            zero_js_core,
            wasm_first_interactivity,
        },
    })
}

// Quality-lint function: validate_benchmark_run_budgets.
fn validate_benchmark_run_budgets(
    report: &BenchmarkRunReport,
    budgets: &BenchmarkRunBudgetArgs,
) -> Result<(), String> {
    if let Some(max) = budgets.max_initial_transfer_bytes {
        let actual = report.metrics.initial_transfer_bytes;
        if actual > max {
            return Err(format!(
                "Benchmark budget failed: initial transfer exceeded, found {actual} bytes with max {max} bytes."
            ));
        }
    }
    if let Some(max) = budgets.max_js_bytes {
        let actual = report.metrics.js_bytes;
        if actual > max {
            return Err(format!(
                "Benchmark budget failed: JS bytes exceeded, found {actual} bytes with max {max} bytes."
            ));
        }
    }
    if let Some(max) = budgets.max_host_adapter_js_bytes {
        let actual = report.metrics.host_adapter_js_bytes;
        if actual > max {
            return Err(format!(
                "Benchmark budget failed: host adapter JS bytes exceeded, found {actual} bytes with max {max} bytes."
            ));
        }
    }
    if let Some(max) = budgets.max_host_boundary_calls {
        let actual = report.metrics.host_boundary_call_sites;
        if actual > max {
            return Err(format!(
                "Benchmark budget failed: host boundary calls exceeded, found {actual} call sites with max {max} call sites."
            ));
        }
    }
    if let Some(max) = budgets.max_patch_ops {
        let actual = report.metrics.patch_ops_max_per_interaction;
        if actual > max {
            return Err(format!(
                "Benchmark budget failed: patch ops exceeded, found {actual} ops with max {max} ops."
            ));
        }
    }
    if let Some(max) = budgets.max_initial_requests {
        let actual = report.metrics.initial_request_count;
        if actual > max {
            return Err(format!(
                "Benchmark budget failed: initial requests exceeded, found {actual} requests with max {max} requests."
            ));
        }
    }
    if let Some(max) = budgets.max_deferred_interactivity_bytes {
        let actual = report.metrics.deferred_interactivity_transfer_bytes;
        if actual > max {
            return Err(format!(
                "Benchmark budget failed: deferred interactivity transfer exceeded, found {actual} bytes with max {max} bytes."
            ));
        }
    }
    Ok(())
}

// Quality-lint function: artifact_len.
fn artifact_len(dist_dir: &Path, output: &str) -> Result<u64, String> {
    if output.is_empty() {
        return Ok(0);
    }

    fs::metadata(dist_dir.join(output))
        .map_err(|err| format!("Cannot read artifact `{output}` metadata: {err}"))
        .map(|metadata| metadata.len())
}

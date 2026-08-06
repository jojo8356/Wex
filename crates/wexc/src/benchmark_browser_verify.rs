use std::{fs, path::Path};

use serde_json::Value;

use super::{
    array_at_path, bool_at_path, parse_f64_flag, parse_json_artifact, parse_u32_flag,
    parse_u64_flag, require_bool_at_path, require_string_at_path, string_at_path, u32_at_path,
    u64_at_path, value_at_path,
};

// Quality-lint function: run_benchmark_browser_verify.
pub(super) fn run_benchmark_browser_verify(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc benchmark-browser-verify [--min-runs <N>] [--require-traces] [--max-fcp-ms <N>] [--max-lcp-ms <N>] [--max-cls <N>] [--max-long-tasks <N>] [--max-total-blocking-ms <N>] [--max-interaction-latency-ms <N>] [--max-p95-fcp-ms <N>] [--max-p95-total-blocking-ms <N>] [--max-p95-interaction-latency-ms <N>] [--max-wasm-instantiate-ms <N>] [--require-wasm-lazy-trigger <event>] [--max-host-adapter-download-ms <N>] [--require-host-adapter-lazy-trigger <event>] [--require-host-adapter-dom-patch-applied] [--max-transfer-bytes <N>] [--max-application-transfer-bytes <N>] [--max-requests <N>] [--max-critical-transfer-bytes <N>] [--max-application-critical-transfer-bytes <N>] [--max-critical-requests <N>] [--max-fcp-ratio-to <baseline:ratio>] [--max-transfer-ratio-to <baseline:ratio>] [--max-application-transfer-ratio-to <baseline:ratio>] [--max-application-critical-transfer-ratio-to <baseline:ratio>] [--max-requests-ratio-to <baseline:ratio>] [--max-navigation-ratio-to <baseline:ratio>] [--require-baseline <name>] <browser-run.json>";
    let mut input = None;
    let mut budgets = BrowserBenchmarkBudgetArgs::default();
    let mut required_baselines = Vec::new();
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--min-runs" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.min_runs = Some(parse_u32_flag("--min-runs", value)?);
                index += 2;
            }
            "--require-traces" => {
                budgets.require_traces = true;
                index += 1;
            }
            "--max-fcp-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_fcp_ms = Some(parse_f64_flag("--max-fcp-ms", value)?);
                index += 2;
            }
            "--max-lcp-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_lcp_ms = Some(parse_f64_flag("--max-lcp-ms", value)?);
                index += 2;
            }
            "--max-cls" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_cls = Some(parse_f64_flag("--max-cls", value)?);
                index += 2;
            }
            "--max-long-tasks" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_long_tasks = Some(parse_u32_flag("--max-long-tasks", value)?);
                index += 2;
            }
            "--max-total-blocking-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_total_blocking_ms =
                    Some(parse_f64_flag("--max-total-blocking-ms", value)?);
                index += 2;
            }
            "--max-interaction-latency-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_interaction_latency_ms =
                    Some(parse_f64_flag("--max-interaction-latency-ms", value)?);
                index += 2;
            }
            "--max-p95-fcp-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_p95_fcp_ms = Some(parse_f64_flag("--max-p95-fcp-ms", value)?);
                index += 2;
            }
            "--max-p95-total-blocking-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_p95_total_blocking_ms =
                    Some(parse_f64_flag("--max-p95-total-blocking-ms", value)?);
                index += 2;
            }
            "--max-p95-interaction-latency-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_p95_interaction_latency_ms =
                    Some(parse_f64_flag("--max-p95-interaction-latency-ms", value)?);
                index += 2;
            }
            "--max-wasm-instantiate-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_wasm_instantiate_ms =
                    Some(parse_f64_flag("--max-wasm-instantiate-ms", value)?);
                index += 2;
            }
            "--require-wasm-lazy-trigger" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.require_wasm_lazy_trigger = Some(value.clone());
                index += 2;
            }
            "--max-host-adapter-download-ms" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_host_adapter_download_ms =
                    Some(parse_f64_flag("--max-host-adapter-download-ms", value)?);
                index += 2;
            }
            "--require-host-adapter-lazy-trigger" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.require_host_adapter_lazy_trigger = Some(value.clone());
                index += 2;
            }
            "--require-host-adapter-dom-patch-applied" => {
                budgets.require_host_adapter_dom_patch_applied = true;
                index += 1;
            }
            "--max-transfer-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_transfer_bytes = Some(parse_u64_flag("--max-transfer-bytes", value)?);
                index += 2;
            }
            "--max-application-transfer-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_application_transfer_bytes =
                    Some(parse_u64_flag("--max-application-transfer-bytes", value)?);
                index += 2;
            }
            "--max-requests" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_requests = Some(parse_u32_flag("--max-requests", value)?);
                index += 2;
            }
            "--max-critical-transfer-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_critical_transfer_bytes =
                    Some(parse_u64_flag("--max-critical-transfer-bytes", value)?);
                index += 2;
            }
            "--max-application-critical-transfer-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_application_critical_transfer_bytes = Some(parse_u64_flag(
                    "--max-application-critical-transfer-bytes",
                    value,
                )?);
                index += 2;
            }
            "--max-critical-requests" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets.max_critical_requests =
                    Some(parse_u32_flag("--max-critical-requests", value)?);
                index += 2;
            }
            "--require-baseline" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                required_baselines.push(value.clone());
                index += 2;
            }
            "--max-fcp-ratio-to" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets
                    .max_fcp_ratio_to
                    .push(parse_ratio_budget_flag("--max-fcp-ratio-to", value)?);
                index += 2;
            }
            "--max-transfer-ratio-to" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets
                    .max_transfer_ratio_to
                    .push(parse_ratio_budget_flag("--max-transfer-ratio-to", value)?);
                index += 2;
            }
            "--max-application-transfer-ratio-to" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets
                    .max_application_transfer_ratio_to
                    .push(parse_ratio_budget_flag(
                        "--max-application-transfer-ratio-to",
                        value,
                    )?);
                index += 2;
            }
            "--max-application-critical-transfer-ratio-to" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets
                    .max_application_critical_transfer_ratio_to
                    .push(parse_ratio_budget_flag(
                        "--max-application-critical-transfer-ratio-to",
                        value,
                    )?);
                index += 2;
            }
            "--max-requests-ratio-to" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets
                    .max_requests_ratio_to
                    .push(parse_ratio_budget_flag("--max-requests-ratio-to", value)?);
                index += 2;
            }
            "--max-navigation-ratio-to" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                budgets
                    .max_navigation_ratio_to
                    .push(parse_ratio_budget_flag("--max-navigation-ratio-to", value)?);
                index += 2;
            }
            value if value.starts_with("--") => return Err(usage.to_string()),
            value => {
                if input.is_some() {
                    return Err(usage.to_string());
                }
                input = Some(Path::new(value).to_path_buf());
                index += 1;
            }
        }
    }

    let input = input.ok_or_else(|| usage.to_string())?;
    let text = fs::read_to_string(&input)
        .map_err(|err| format!("Cannot read browser benchmark `{}`: {err}", input.display()))?;
    let json = parse_json_artifact(&text, "browser_benchmark")?;
    let base_dir = input.parent().unwrap_or_else(|| Path::new("."));
    verify_browser_benchmark_result(&json, &budgets, &required_baselines, base_dir)?;
    println!("Wex browser benchmark verify passed -> {}", input.display());
    Ok(())
}

#[derive(Debug, Default, Clone, PartialEq)]
// Quality-lint struct: BrowserBenchmarkBudgetArgs.
struct BrowserBenchmarkBudgetArgs {
    min_runs: Option<u32>,
    require_traces: bool,
    max_fcp_ms: Option<f64>,
    max_lcp_ms: Option<f64>,
    max_cls: Option<f64>,
    max_long_tasks: Option<u32>,
    max_total_blocking_ms: Option<f64>,
    max_interaction_latency_ms: Option<f64>,
    max_p95_fcp_ms: Option<f64>,
    max_p95_total_blocking_ms: Option<f64>,
    max_p95_interaction_latency_ms: Option<f64>,
    max_wasm_instantiate_ms: Option<f64>,
    require_wasm_lazy_trigger: Option<String>,
    max_host_adapter_download_ms: Option<f64>,
    require_host_adapter_lazy_trigger: Option<String>,
    require_host_adapter_dom_patch_applied: bool,
    max_transfer_bytes: Option<u64>,
    max_application_transfer_bytes: Option<u64>,
    max_requests: Option<u32>,
    max_critical_transfer_bytes: Option<u64>,
    max_application_critical_transfer_bytes: Option<u64>,
    max_critical_requests: Option<u32>,
    max_fcp_ratio_to: Vec<RatioBudget>,
    max_transfer_ratio_to: Vec<RatioBudget>,
    max_application_transfer_ratio_to: Vec<RatioBudget>,
    max_application_critical_transfer_ratio_to: Vec<RatioBudget>,
    max_requests_ratio_to: Vec<RatioBudget>,
    max_navigation_ratio_to: Vec<RatioBudget>,
}

#[derive(Debug, Clone, PartialEq)]
// Quality-lint struct: RatioBudget.
struct RatioBudget {
    baseline: String,
    max_ratio: f64,
}

#[derive(Debug, Clone, Copy, PartialEq)]
// Quality-lint struct: F64BudgetCheck.
struct F64BudgetCheck<'a> {
    max: Option<f64>,
    label: &'a str,
    path: &'a [&'a str],
    unit: &'a str,
}

// Quality-lint impl block.
impl<'a> F64BudgetCheck<'a> {
    // Quality-lint function: new.
    fn new(max: Option<f64>, label: &'a str, path: &'a [&'a str], unit: &'a str) -> Self {
        Self {
            max,
            label,
            path,
            unit,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Quality-lint struct: U32BudgetCheck.
struct U32BudgetCheck<'a> {
    max: Option<u32>,
    label: &'a str,
    path: &'a [&'a str],
}

// Quality-lint impl block.
impl<'a> U32BudgetCheck<'a> {
    // Quality-lint function: new.
    fn new(max: Option<u32>, label: &'a str, path: &'a [&'a str]) -> Self {
        Self { max, label, path }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Quality-lint struct: U64BudgetCheck.
struct U64BudgetCheck<'a> {
    max: Option<u64>,
    label: &'a str,
    path: &'a [&'a str],
}

// Quality-lint impl block.
impl<'a> U64BudgetCheck<'a> {
    // Quality-lint function: new.
    fn new(max: Option<u64>, label: &'a str, path: &'a [&'a str]) -> Self {
        Self { max, label, path }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Quality-lint enum: RatioMetricPath.
enum RatioMetricPath<'a> {
    F64(&'a [&'a str]),
    U32(&'a [&'a str]),
    U64(&'a [&'a str]),
}

#[derive(Debug, Clone, Copy, PartialEq)]
// Quality-lint struct: RatioBudgetCheck.
struct RatioBudgetCheck<'a> {
    budgets: &'a [RatioBudget],
    label: &'a str,
    metric: RatioMetricPath<'a>,
}

// Quality-lint impl block.
impl<'a> RatioBudgetCheck<'a> {
    // Quality-lint function: new.
    fn new(budgets: &'a [RatioBudget], label: &'a str, metric: RatioMetricPath<'a>) -> Self {
        Self {
            budgets,
            label,
            metric,
        }
    }
}

// Quality-lint function: verify_browser_benchmark_result.
fn verify_browser_benchmark_result(
    json: &Value,
    budgets: &BrowserBenchmarkBudgetArgs,
    required_baselines: &[String],
    base_dir: &Path,
) -> Result<(), String> {
    require_string_at_path(
        json,
        "browser_benchmark",
        &["schema_version"],
        "wex.browser-benchmark-run.v1",
    )?;
    let results = array_at_path(json, "browser_benchmark", &["results"])?;
    if let Some(min_runs) = budgets.min_runs {
        let run_count = u32_at_path(json, "browser_benchmark", &["run_count"])?;
        if run_count < min_runs {
            return Err(format!(
                "Browser benchmark verify failed: run_count {run_count} is below required minimum {min_runs}."
            ));
        }
    }
    let wex = results
        .iter()
        .find(|result| {
            result
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|name| name == "wex")
        })
        .ok_or_else(|| "Browser benchmark verify failed: missing `wex` result.".to_string())?;

    require_bool_at_path(wex, "browser_benchmark", &["application_js"], false)?;
    for baseline in required_baselines {
        if !results.iter().any(|result| {
            result
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|name| name == baseline)
        }) {
            return Err(format!(
                "Browser benchmark verify failed: missing required baseline `{baseline}`."
            ));
        }
    }
    if let Some(min_runs) = budgets.min_runs {
        verify_browser_benchmark_min_runs(results, min_runs)?;
    }
    if budgets.require_traces {
        verify_browser_benchmark_traces(results, base_dir)?;
    }

    verify_f64_budget_checks(
        wex,
        &[
            F64BudgetCheck::new(budgets.max_fcp_ms, "FCP", &["metrics", "fcp_ms"], "ms"),
            F64BudgetCheck::new(
                budgets.max_lcp_ms,
                "LCP",
                &["metrics", "browser_result", "metrics", "lcp_ms"],
                "ms",
            ),
            F64BudgetCheck::new(
                budgets.max_cls,
                "CLS",
                &["metrics", "browser_result", "metrics", "cls"],
                "",
            ),
            F64BudgetCheck::new(
                budgets.max_total_blocking_ms,
                "total blocking time",
                &["metrics", "total_blocking_time_ms"],
                "ms",
            ),
            F64BudgetCheck::new(
                budgets.max_interaction_latency_ms,
                "synthetic interaction latency",
                &["metrics", "synthetic_interaction_latency_ms"],
                "ms",
            ),
            F64BudgetCheck::new(
                budgets.max_p95_fcp_ms,
                "p95 FCP",
                &["summary", "fcp_ms", "p95"],
                "ms",
            ),
            F64BudgetCheck::new(
                budgets.max_p95_total_blocking_ms,
                "p95 total blocking time",
                &["summary", "total_blocking_time_ms", "p95"],
                "ms",
            ),
            F64BudgetCheck::new(
                budgets.max_p95_interaction_latency_ms,
                "p95 synthetic interaction latency",
                &["summary", "synthetic_interaction_latency_ms", "p95"],
                "ms",
            ),
            F64BudgetCheck::new(
                budgets.max_wasm_instantiate_ms,
                "Wasm instantiate",
                &[
                    "metrics",
                    "browser_result",
                    "metrics",
                    "wasm_download_compile_instantiate_ms",
                ],
                "ms",
            ),
        ],
    )?;
    if let Some(expected) = &budgets.require_wasm_lazy_trigger {
        let actual = string_at_path(
            wex,
            "browser_benchmark",
            &["metrics", "browser_result", "metrics", "wasm_lazy_trigger"],
        )?;
        if &actual != expected {
            return Err(format!(
                "Browser benchmark verify failed: Wasm lazy trigger `{actual}` did not match required `{expected}`."
            ));
        }
    }
    verify_f64_budget_checks(
        wex,
        &[F64BudgetCheck::new(
            budgets.max_host_adapter_download_ms,
            "host adapter download",
            &[
                "metrics",
                "browser_result",
                "metrics",
                "host_adapter_download_ms",
            ],
            "ms",
        )],
    )?;
    if let Some(expected) = &budgets.require_host_adapter_lazy_trigger {
        let actual = string_at_path(
            wex,
            "browser_benchmark",
            &[
                "metrics",
                "browser_result",
                "metrics",
                "host_adapter_lazy_trigger",
            ],
        )?;
        if &actual != expected {
            return Err(format!(
                "Browser benchmark verify failed: host adapter lazy trigger `{actual}` did not match required `{expected}`."
            ));
        }
    }
    if budgets.require_host_adapter_dom_patch_applied {
        let actual = bool_at_path(
            wex,
            "browser_benchmark",
            &[
                "metrics",
                "browser_result",
                "metrics",
                "host_adapter_dom_patch_applied",
            ],
        )?;
        if !actual {
            return Err(
                "Browser benchmark verify failed: host adapter DOM patch was not applied."
                    .to_string(),
            );
        }
    }
    verify_u32_budget_checks(
        wex,
        &[
            U32BudgetCheck::new(
                budgets.max_long_tasks,
                "long tasks",
                &["metrics", "browser_result", "metrics", "long_task_count"],
            ),
            U32BudgetCheck::new(
                budgets.max_requests,
                "requests",
                &["metrics", "request_count"],
            ),
            U32BudgetCheck::new(
                budgets.max_critical_requests,
                "critical requests",
                &["metrics", "critical_request_count"],
            ),
        ],
    )?;
    verify_u64_budget_checks(
        wex,
        &[
            U64BudgetCheck::new(
                budgets.max_transfer_bytes,
                "transfer",
                &["metrics", "transfer_size_bytes"],
            ),
            U64BudgetCheck::new(
                budgets.max_application_transfer_bytes,
                "application transfer",
                &["metrics", "application_transfer_estimate_bytes"],
            ),
            U64BudgetCheck::new(
                budgets.max_critical_transfer_bytes,
                "critical transfer",
                &["metrics", "critical_transfer_size_bytes"],
            ),
            U64BudgetCheck::new(
                budgets.max_application_critical_transfer_bytes,
                "application critical transfer",
                &["metrics", "application_critical_transfer_estimate_bytes"],
            ),
        ],
    )?;
    verify_ratio_budget_checks(
        results,
        wex,
        &[
            RatioBudgetCheck::new(
                &budgets.max_fcp_ratio_to,
                "FCP",
                RatioMetricPath::F64(&["metrics", "fcp_ms"]),
            ),
            RatioBudgetCheck::new(
                &budgets.max_transfer_ratio_to,
                "transfer",
                RatioMetricPath::U64(&["metrics", "transfer_size_bytes"]),
            ),
            RatioBudgetCheck::new(
                &budgets.max_application_transfer_ratio_to,
                "application transfer",
                RatioMetricPath::U64(&["metrics", "application_transfer_estimate_bytes"]),
            ),
            RatioBudgetCheck::new(
                &budgets.max_application_critical_transfer_ratio_to,
                "application critical transfer",
                RatioMetricPath::U64(&["metrics", "application_critical_transfer_estimate_bytes"]),
            ),
            RatioBudgetCheck::new(
                &budgets.max_requests_ratio_to,
                "requests",
                RatioMetricPath::U32(&["metrics", "request_count"]),
            ),
            RatioBudgetCheck::new(
                &budgets.max_navigation_ratio_to,
                "navigation duration",
                RatioMetricPath::F64(&["metrics", "navigation_duration_ms"]),
            ),
        ],
    )?;

    Ok(())
}

// Quality-lint function: find_browser_benchmark_result.
fn find_browser_benchmark_result<'a>(
    results: &'a [Value],
    name: &str,
) -> Result<&'a Value, String> {
    results
        .iter()
        .find(|result| {
            result
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|actual| actual == name)
        })
        .ok_or_else(|| {
            format!("Browser benchmark verify failed: missing baseline `{name}` for ratio budget.")
        })
}

// Quality-lint function: verify_browser_benchmark_min_runs.
fn verify_browser_benchmark_min_runs(results: &[Value], min_runs: u32) -> Result<(), String> {
    for result in results {
        let name = result
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("<unnamed>");
        let runs = array_at_path(result, "browser_benchmark", &["runs"])?;
        if runs.len() < min_runs as usize {
            return Err(format!(
                "Browser benchmark verify failed: result `{name}` has {} run samples, below required minimum {min_runs}.",
                runs.len()
            ));
        }
    }
    Ok(())
}

// Quality-lint function: verify_browser_benchmark_traces.
fn verify_browser_benchmark_traces(results: &[Value], base_dir: &Path) -> Result<(), String> {
    for result in results {
        let name = result
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("<unnamed>");
        let runs = array_at_path(result, "browser_benchmark", &["runs"])?;
        if runs.is_empty() {
            return Err(format!(
                "Browser benchmark verify failed: result `{name}` has no runs for trace verification."
            ));
        }
        for run in runs {
            let run_index = run
                .get("run_index")
                .and_then(Value::as_u64)
                .unwrap_or_default();
            let trace_file = string_at_path(
                run,
                "browser_benchmark",
                &["metrics", "trace_file"],
            )
            .map_err(|_| {
                format!(
                    "Browser benchmark verify failed: result `{name}` run {run_index} is missing metrics.trace_file."
                )
            })?;
            let trace_path = Path::new(&trace_file);
            let trace_path = if trace_path.is_absolute() {
                trace_path.to_path_buf()
            } else {
                base_dir.join(trace_path)
            };
            if !trace_path.is_file() {
                return Err(format!(
                    "Browser benchmark verify failed: trace file for result `{name}` run {run_index} does not exist: {}.",
                    trace_path.display()
                ));
            }
        }
    }
    Ok(())
}

// Quality-lint function: required_f64_at_path.
fn required_f64_at_path(value: &Value, artifact: &str, path: &[&str]) -> Result<f64, String> {
    value_at_path(value, artifact, path)?
        .as_f64()
        .ok_or_else(|| {
            format!(
                "Browser benchmark verify failed: field `{}` must be a JSON number.",
                path.join(".")
            )
        })
}

// Quality-lint function: verify_f64_budget_checks.
fn verify_f64_budget_checks(value: &Value, checks: &[F64BudgetCheck<'_>]) -> Result<(), String> {
    for check in checks {
        let Some(max) = check.max else {
            continue;
        };
        let actual = required_f64_at_path(value, "browser_benchmark", check.path)?;
        fail_if_f64_over(check.label, actual, max, check.unit)?;
    }
    Ok(())
}

// Quality-lint function: verify_u32_budget_checks.
fn verify_u32_budget_checks(value: &Value, checks: &[U32BudgetCheck<'_>]) -> Result<(), String> {
    for check in checks {
        let Some(max) = check.max else {
            continue;
        };
        let actual = u32_at_path(value, "browser_benchmark", check.path)?;
        if actual > max {
            return Err(format!(
                "Browser benchmark budget failed: {} exceeded, found {actual} with max {max}.",
                check.label
            ));
        }
    }
    Ok(())
}

// Quality-lint function: verify_u64_budget_checks.
fn verify_u64_budget_checks(value: &Value, checks: &[U64BudgetCheck<'_>]) -> Result<(), String> {
    for check in checks {
        let Some(max) = check.max else {
            continue;
        };
        let actual = u64_at_path(value, "browser_benchmark", check.path)?;
        if actual > max {
            return Err(format!(
                "Browser benchmark budget failed: {} exceeded, found {actual} bytes with max {max} bytes.",
                check.label
            ));
        }
    }
    Ok(())
}

// Quality-lint function: verify_ratio_budget_checks.
fn verify_ratio_budget_checks(
    results: &[Value],
    wex: &Value,
    checks: &[RatioBudgetCheck<'_>],
) -> Result<(), String> {
    for check in checks {
        for budget in check.budgets {
            let baseline = find_browser_benchmark_result(results, &budget.baseline)?;
            let actual = read_ratio_metric(wex, check.metric)?;
            let baseline_value = read_ratio_metric(baseline, check.metric)?;
            fail_if_ratio_over(
                check.label,
                &budget.baseline,
                actual,
                baseline_value,
                budget.max_ratio,
            )?;
        }
    }
    Ok(())
}

// Quality-lint function: read_ratio_metric.
fn read_ratio_metric(value: &Value, metric: RatioMetricPath<'_>) -> Result<f64, String> {
    match metric {
        RatioMetricPath::F64(path) => required_f64_at_path(value, "browser_benchmark", path),
        RatioMetricPath::U32(path) => Ok(u32_at_path(value, "browser_benchmark", path)? as f64),
        RatioMetricPath::U64(path) => Ok(u64_at_path(value, "browser_benchmark", path)? as f64),
    }
}

// Quality-lint function: fail_if_f64_over.
fn fail_if_f64_over(label: &str, actual: f64, max: f64, unit: &str) -> Result<(), String> {
    if actual <= max {
        return Ok(());
    }
    let suffix = if unit.is_empty() { "" } else { " " };
    Err(format!(
        "Browser benchmark budget failed: {label} exceeded, found {actual}{suffix}{unit} with max {max}{suffix}{unit}."
    ))
}

// Quality-lint function: fail_if_ratio_over.
fn fail_if_ratio_over(
    label: &str,
    baseline: &str,
    actual: f64,
    baseline_value: f64,
    max_ratio: f64,
) -> Result<(), String> {
    if baseline_value <= 0.0 {
        return Err(format!(
            "Browser benchmark verify failed: baseline `{baseline}` {label} value must be greater than 0 for ratio budget."
        ));
    }
    let ratio = actual / baseline_value;
    if ratio <= max_ratio {
        return Ok(());
    }
    Err(format!(
        "Browser benchmark budget failed: {label} ratio to `{baseline}` exceeded, found {ratio} with max {max_ratio}."
    ))
}

// Quality-lint function: parse_ratio_budget_flag.
fn parse_ratio_budget_flag(flag: &str, value: &str) -> Result<RatioBudget, String> {
    let Some((baseline, ratio)) = value.split_once(':') else {
        return Err(format!(
            "Invalid {flag} value `{value}`. Expected <baseline>:<ratio>."
        ));
    };
    let baseline = baseline.trim();
    if baseline.is_empty() {
        return Err(format!(
            "Invalid {flag} value `{value}`. Baseline name is required."
        ));
    }
    let max_ratio = parse_f64_flag(flag, ratio.trim())?;
    if max_ratio <= 0.0 {
        return Err(format!(
            "Invalid {flag} value `{value}`. Ratio must be greater than 0."
        ));
    }
    Ok(RatioBudget {
        baseline: baseline.to_string(),
        max_ratio,
    })
}

use serde_json::Value;

use super::json_path::{
    array_at_path, require_bool_at_path, require_string_array_contains_all_at_path,
    require_string_at_path, string_at_path, value_at_path,
};

// Quality-lint function: verify_report_json.
pub(super) fn verify_report_json(report: &Value) -> Result<(), String> {
    require_string_at_path(report, "report.json", &["schema_version"], "wex.report.v1")?;
    require_empty_array_at_path(report, "report.json", &["core", "js_dependency"])?;
    require_u64_at_path(report, "report.json", &["core", "js_dependency_bytes"], 0)?;
    require_bool_at_path(
        report,
        "report.json",
        &["core", "uses_application_js"],
        false,
    )?;
    require_bool_at_path(
        report,
        "report.json",
        &["core", "uses_js_framework_runtime"],
        false,
    )?;
    require_u64_at_path(
        report,
        "report.json",
        &["performance", "initial_transfer", "js_bytes"],
        0,
    )?;
    require_u64_at_path(
        report,
        "report.json",
        &["performance", "loading", "parser_blocking_script_bytes"],
        0,
    )?;
    require_bool_at_path(
        report,
        "report.json",
        &["performance", "loading", "wasm_blocks_first_render"],
        false,
    )?;
    let requires_wasm = !string_at_path(report, "report.json", &["outputs", "wasm"])?.is_empty();
    if requires_wasm {
        require_string_array_contains_all_at_path(
            report,
            "report.json",
            &["performance", "loading", "wasm_lazy_trigger_events"],
            &["pointerdown", "focusin", "click"],
        )?;
        require_string_at_path(
            report,
            "report.json",
            &["performance", "loading", "wasm_readiness_contract"],
            "wasm_ready_before_handler_dispatch",
        )?;
    } else {
        require_empty_array_at_path(
            report,
            "report.json",
            &["performance", "loading", "wasm_lazy_trigger_events"],
        )?;
        require_string_at_path(
            report,
            "report.json",
            &["performance", "loading", "wasm_readiness_contract"],
            "not_required",
        )?;
    }
    require_bool_at_path(
        report,
        "report.json",
        &["performance", "memory", "listener_cleanup_complete"],
        true,
    )?;
    string_at_path(report, "report.json", &["outputs", "patch_plan"])?;
    string_at_path(report, "report.json", &["outputs", "wasm_loading_manifest"])?;
    reject_optional_javascript_strategy(report)?;

    Ok(())
}

// Quality-lint function: require_empty_array_at_path.
fn require_empty_array_at_path(value: &Value, artifact: &str, path: &[&str]) -> Result<(), String> {
    let array = array_at_path(value, artifact, path)?;
    if !array.is_empty() {
        return Err(format!(
            "Wex verify failed: artifact `{artifact}` field `{}` must be an empty JSON array.",
            path.join(".")
        ));
    }
    Ok(())
}

// Quality-lint function: require_u64_at_path.
fn require_u64_at_path(
    value: &Value,
    artifact: &str,
    path: &[&str],
    expected: u64,
) -> Result<(), String> {
    let actual = value_at_path(value, artifact, path)?
        .as_u64()
        .ok_or_else(|| {
            format!(
                "Wex verify failed: artifact `{artifact}` field `{}` must be a JSON integer.",
                path.join(".")
            )
        })?;
    if actual != expected {
        return Err(format!(
            "Wex verify failed: artifact `{artifact}` field `{}` is `{actual}`, expected `{expected}`.",
            path.join(".")
        ));
    }
    Ok(())
}

// Quality-lint function: reject_optional_javascript_strategy.
fn reject_optional_javascript_strategy(report: &Value) -> Result<(), String> {
    for feature in array_at_path(report, "report.json", &["features"])? {
        if feature
            .get("strategy")
            .and_then(Value::as_str)
            .is_some_and(|strategy| strategy == "optional_javascript")
        {
            let name = feature
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("<unknown>");
            return Err(format!(
                "Wex verify failed: feature `{name}` uses optional_javascript, which is not allowed in core reports."
            ));
        }
    }
    Ok(())
}

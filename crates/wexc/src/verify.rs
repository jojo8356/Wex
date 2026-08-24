use std::{fs, path::Path};

use serde::Deserialize;
use serde_json::Value;
use wex_compiler::OutputReport;

use super::artifact_path::validate_artifact_output;
use super::{
    json_path::{
        array_at_path, bool_at_path, optional_string_at_path, require_bool_at_path,
        require_string_array_contains_all_at_path, require_string_at_path, string_at_path,
        u32_at_path, value_at_path,
    },
    report_verify::verify_report_json,
    require_absolute_canonical_url,
};

#[derive(Clone, Debug, Eq, PartialEq, Ord, PartialOrd)]
// Quality-lint struct: DomHandlePolicyKey.
struct DomHandlePolicyKey {
    handle_id: String,
    render_node_id: u64,
}

// Quality-lint function: run_verify.
pub(super) fn run_verify(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc verify [--strict] <report.json|dist-dir>";
    let mut strict = false;
    let mut target = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--strict" => {
                strict = true;
                index += 1;
            }
            value if value.starts_with("--") => return Err(usage.to_string()),
            value => {
                if target.is_some() {
                    return Err(usage.to_string());
                }
                target = Some(Path::new(value).to_path_buf());
                index += 1;
            }
        }
    }

    let target = target.ok_or_else(|| usage.to_string())?;
    let report_path = if target.is_dir() {
        target.join("report.json")
    } else {
        target.clone()
    };
    let report = fs::read_to_string(&report_path)
        .map_err(|err| format!("Cannot read report `{}`: {err}", report_path.display()))?;
    let report_json = parse_json_artifact(&report, "report.json")?;

    if strict {
        let dist_dir = report_path
            .parent()
            .ok_or_else(|| "Cannot resolve report parent directory.".to_string())?;
        let outputs = extract_outputs_from_report(&report_json)?;
        let required_outputs = required_outputs(&outputs);
        for output in &required_outputs {
            reject_unsafe_report_output(output)?;
        }
        verify_report_json(&report_json)?;
        for output in &required_outputs {
            let path = dist_dir.join(output);
            if !path.is_file() {
                return Err(format!(
                    "Wex verify failed: required artifact `{}` is missing.",
                    path.display()
                ));
            }
        }
        verify_strict_artifact_consistency(dist_dir, &report_json, &outputs)?;
    } else {
        verify_report_json(&report_json)?;
    }

    println!("Wex verify passed -> {}", report_path.display());
    Ok(())
}

#[derive(Debug, Deserialize)]
// Quality-lint struct: VerifiedReportEnvelope.
struct VerifiedReportEnvelope {
    outputs: OutputReport,
}

#[derive(Debug, Deserialize)]
// Quality-lint struct: DomHandlePolicyEntry.
struct DomHandlePolicyEntry {
    handle_id: String,
    render_node_id: u64,
}

// Quality-lint function: required_outputs.
pub(super) fn required_outputs(outputs: &OutputReport) -> Vec<String> {
    outputs
        .present_entries()
        .map(|(_, output)| output.to_string())
        .collect()
}

// Quality-lint function: extract_outputs_from_report.
pub(super) fn extract_outputs_from_report(report: &Value) -> Result<OutputReport, String> {
    serde_json::from_value::<VerifiedReportEnvelope>(report.clone())
        .map(|envelope| envelope.outputs)
        .map_err(|err| {
            format!("Wex verify failed: artifact `report.json` field `outputs` is invalid: {err}.")
        })
}

// Quality-lint function: verify_strict_artifact_consistency.
fn verify_strict_artifact_consistency(
    dist_dir: &Path,
    report: &Value,
    outputs: &OutputReport,
) -> Result<(), String> {
    let component = string_at_path(report, "report.json", &["component", "name"])?;
    verify_nonempty_artifact(dist_dir, &outputs.html, "html")?;
    verify_nonempty_artifact(dist_dir, &outputs.sitemap, "sitemap")?;
    let html_text = read_dist_artifact(dist_dir, &outputs.html)?;
    require_static_seo_head(report, &html_text)?;
    let sitemap_text = read_dist_artifact(dist_dir, &outputs.sitemap)?;
    require_sitemap_output(report, &outputs.html, &sitemap_text)?;
    let requires_wasm = !outputs.wasm.is_empty();
    if requires_wasm {
        verify_nonempty_artifact(dist_dir, &outputs.wasm, "wasm")?;
    }

    let bindings_json = if outputs.bindings.is_empty() {
        None
    } else {
        let bindings = read_dist_artifact(dist_dir, &outputs.bindings)?;
        let bindings_json = parse_json_artifact(&bindings, "bindings")?;
        require_string_at_path(&bindings_json, "bindings", &["component_name"], &component)?;
        if requires_wasm {
            require_binding_names(
                &bindings_json,
                &[
                    "click.event",
                    "listener.attach",
                    "listener.detach",
                    "dom.handle",
                    "component.unmount",
                    "dom.apply_patch_batch",
                ],
            )?;
        }
        require_all_bindings_approved(&bindings_json)?;
        if requires_wasm {
            require_cleanup_binding(&bindings_json)?;
        }
        Some(bindings_json)
    };

    if !outputs.patch_plan.is_empty() {
        let patch = read_dist_artifact(dist_dir, &outputs.patch_plan)?;
        let patch_json = parse_json_artifact(&patch, "patch_plan")?;
        require_string_at_path(&patch_json, "patch_plan", &["component_name"], &component)?;
        require_string_at_path(
            &patch_json,
            "patch_plan",
            &["batching_strategy"],
            "single_host_call_per_interaction",
        )?;
        if requires_wasm {
            require_patch_plan_ops(&patch_json)?;
        }
    }

    let patch_compact = read_dist_artifact(dist_dir, &outputs.patch_buffer_compact)?;
    let patch_compact_json = parse_json_artifact(&patch_compact, "patch_buffer_compact")?;
    if requires_wasm {
        require_patch_buffer_compact(&patch_compact_json, &component)?;
    }

    if requires_wasm {
        if !outputs.wasm_loading_manifest.is_empty() {
            let loading = read_dist_artifact(dist_dir, &outputs.wasm_loading_manifest)?;
            let loading_json = parse_json_artifact(&loading, "wasm_loading_manifest")?;
            require_string_at_path(
                &loading_json,
                "wasm_loading_manifest",
                &["component_name"],
                &component,
            )?;
            require_string_at_path(
                &loading_json,
                "wasm_loading_manifest",
                &["wasm"],
                &outputs.wasm,
            )?;
            require_string_at_path(
                &loading_json,
                "wasm_loading_manifest",
                &["instantiate"],
                "instantiateStreaming",
            )?;
            require_string_at_path(
                &loading_json,
                "wasm_loading_manifest",
                &["mime"],
                "application/wasm",
            )?;
            require_bool_at_path(
                &loading_json,
                "wasm_loading_manifest",
                &["blocks_first_render"],
                false,
            )?;
            require_string_array_contains_all_at_path(
                &loading_json,
                "wasm_loading_manifest",
                &["trigger_events"],
                &["pointerdown", "focusin", "click"],
            )?;
            require_string_at_path(
                &loading_json,
                "wasm_loading_manifest",
                &["readiness_contract"],
                "wasm_ready_before_handler_dispatch",
            )?;
        }

        let runtime_json = if outputs.runtime_adapter.is_empty() {
            None
        } else {
            let runtime = read_dist_artifact(dist_dir, &outputs.runtime_adapter)?;
            let runtime_json = parse_json_artifact(&runtime, "runtime_adapter")?;
            require_string_at_path(
                &runtime_json,
                "runtime_adapter",
                &["schema_version"],
                "wex.runtime-adapter.v1",
            )?;
            require_string_at_path(
                &runtime_json,
                "runtime_adapter",
                &["component_name"],
                &component,
            )?;
            require_bool_at_path(
                &runtime_json,
                "runtime_adapter",
                &["core_js_required"],
                false,
            )?;
            require_string_at_path(
                &runtime_json,
                "runtime_adapter",
                &["wasm_loading"],
                "defer_until_interactive",
            )?;
            require_string_array_contains_all_at_path(
                &runtime_json,
                "runtime_adapter",
                &["trigger_events"],
                &["pointerdown", "focusin", "click"],
            )?;
            require_string_at_path(
                &runtime_json,
                "runtime_adapter",
                &["readiness_contract"],
                "wasm_ready_before_handler_dispatch",
            )?;
            require_string_array_contains_all_at_path(
                &runtime_json,
                "runtime_adapter",
                &["phases"],
                &[
                    "attach_listeners",
                    "ensure_wasm_ready",
                    "dispatch_handler",
                    "apply_patch_batch",
                    "cleanup_listeners",
                ],
            )?;
            require_runtime_adapter_listener(&runtime_json)?;
            require_runtime_adapter_dom_handle_policy(&runtime_json)?;
            Some(runtime_json)
        };

        let runtime_compact = read_dist_artifact(dist_dir, &outputs.runtime_adapter_compact)?;
        let runtime_compact_json =
            parse_json_artifact(&runtime_compact, "runtime_adapter_compact")?;
        require_runtime_adapter_compact(&runtime_compact_json, &component)?;
        require_dom_handle_policy_consistency(
            bindings_json.as_ref(),
            report,
            runtime_json.as_ref(),
            &runtime_compact_json,
        )?;

        let browser_host_adapter = read_dist_artifact(dist_dir, &outputs.browser_host_adapter)?;
        require_browser_host_adapter_js(&browser_host_adapter, &component)?;
    }

    Ok(())
}

// Quality-lint function: verify_nonempty_artifact.
fn verify_nonempty_artifact(dist_dir: &Path, output: &str, label: &str) -> Result<(), String> {
    let path = dist_dir.join(output);
    let bytes = fs::metadata(&path)
        .map_err(|err| format!("Cannot read `{}` metadata: {err}", path.display()))?
        .len();
    if bytes == 0 {
        return Err(format!(
            "Wex verify failed: {label} artifact `{}` is empty.",
            path.display()
        ));
    }
    Ok(())
}

// Quality-lint function: read_dist_artifact.
fn read_dist_artifact(dist_dir: &Path, output: &str) -> Result<String, String> {
    let path = dist_dir.join(output);
    fs::read_to_string(&path)
        .map_err(|err| format!("Cannot read artifact `{}`: {err}", path.display()))
}

// Quality-lint function: parse_json_artifact.
pub(super) fn parse_json_artifact(text: &str, artifact: &str) -> Result<Value, String> {
    serde_json::from_str(text)
        .map_err(|err| format!("Wex verify failed: artifact `{artifact}` is invalid JSON: {err}."))
}

// Quality-lint function: require_binding_names.
fn require_binding_names(value: &Value, required: &[&str]) -> Result<(), String> {
    let bindings = array_at_path(value, "bindings", &["bindings"])?;
    for name in required {
        if !bindings.iter().any(|binding| {
            binding
                .get("name")
                .and_then(Value::as_str)
                .is_some_and(|actual| actual == *name)
        }) {
            return Err(format!(
                "Wex verify failed: artifact `bindings` is missing required binding `{name}`."
            ));
        }
    }
    Ok(())
}

// Quality-lint function: require_all_bindings_approved.
fn require_all_bindings_approved(value: &Value) -> Result<(), String> {
    let bindings = array_at_path(value, "bindings", &["bindings"])?;
    for binding in bindings {
        if !binding
            .get("approved_by_architecture")
            .and_then(Value::as_bool)
            .unwrap_or(false)
        {
            let name = binding
                .get("name")
                .and_then(Value::as_str)
                .unwrap_or("<unknown>");
            return Err(format!(
                "Wex verify failed: artifact `bindings` binding `{name}` is not approved by architecture."
            ));
        }
    }
    Ok(())
}

// Quality-lint function: require_cleanup_binding.
fn require_cleanup_binding(value: &Value) -> Result<(), String> {
    let bindings = array_at_path(value, "bindings", &["bindings"])?;
    if bindings.iter().any(|binding| {
        binding
            .get("cleanup_required")
            .and_then(Value::as_bool)
            .unwrap_or(false)
    }) {
        return Ok(());
    }

    Err("Wex verify failed: artifact `bindings` has no cleanup-required binding.".to_string())
}

// Quality-lint function: require_patch_plan_ops.
fn require_patch_plan_ops(value: &Value) -> Result<(), String> {
    let ops = array_at_path(value, "patch_plan", &["ops"])?;
    if ops.is_empty() {
        return Err("Wex verify failed: artifact `patch_plan` has no patch ops.".to_string());
    }

    if !ops.iter().any(|op| {
        op.get("host_binding")
            .and_then(Value::as_str)
            .is_some_and(|host_binding| host_binding == "dom.apply_patch_batch")
    }) {
        return Err(
            "Wex verify failed: artifact `patch_plan` is missing host binding `dom.apply_patch_batch`."
                .to_string(),
        );
    }

    let buffers = array_at_path(value, "patch_plan", &["buffers"])?;
    if buffers.is_empty() {
        return Err("Wex verify failed: artifact `patch_plan` has no patch buffers.".to_string());
    }
    let has_structured_patch = buffers.iter().any(|buffer| {
        buffer
            .get("ops")
            .and_then(Value::as_array)
            .is_some_and(|ops| {
                ops.iter().any(|op| {
                    op.get("op")
                        .and_then(Value::as_str)
                        .is_some_and(|op| matches!(op, "set_attribute" | "set_text"))
                        && op.get("target_node_id").and_then(Value::as_u64).is_some()
                        && op.get("name").and_then(Value::as_str).is_some()
                        && op.get("value").and_then(Value::as_str).is_some()
                })
            })
    });
    if !has_structured_patch {
        return Err(
            "Wex verify failed: artifact `patch_plan` has no structured patch op.".to_string(),
        );
    }

    Ok(())
}

// Quality-lint function: require_patch_buffer_compact.
fn require_patch_buffer_compact(value: &Value, component: &str) -> Result<(), String> {
    let version = u32_at_path(value, "patch_buffer_compact", &["v"])?;
    if version != 1 {
        return Err(format!(
            "Wex verify failed: artifact `patch_buffer_compact` version `{version}` is unsupported."
        ));
    }
    require_string_at_path(value, "patch_buffer_compact", &["c"], component)?;
    let buffers = array_at_path(value, "patch_buffer_compact", &["b"])?;
    if buffers.is_empty() {
        return Err(
            "Wex verify failed: artifact `patch_buffer_compact` has no compact buffers."
                .to_string(),
        );
    }
    let has_compact_patch = buffers.iter().any(|buffer| {
        buffer
            .as_array()
            .and_then(|items| items.get(3))
            .and_then(Value::as_array)
            .is_some_and(|ops| {
                ops.iter().any(|op| {
                    op.as_array().is_some_and(|items| {
                        matches!(items.first().and_then(Value::as_str), Some("a" | "t"))
                            && items.get(1).and_then(Value::as_u64).is_some()
                            && items.get(2).and_then(Value::as_str).is_some()
                            && items.get(3).and_then(Value::as_str).is_some()
                    })
                })
            })
    });
    if !has_compact_patch {
        return Err(
            "Wex verify failed: artifact `patch_buffer_compact` has no compact patch op."
                .to_string(),
        );
    }
    Ok(())
}

// Quality-lint function: require_runtime_adapter_listener.
fn require_runtime_adapter_listener(value: &Value) -> Result<(), String> {
    let listeners = array_at_path(value, "runtime_adapter", &["listener_bindings"])?;
    if !listeners.iter().any(|listener| {
        listener
            .get("event")
            .and_then(Value::as_str)
            .is_some_and(|event| event == "click")
            && listener
                .get("readiness_contract")
                .and_then(Value::as_str)
                .is_some_and(|contract| contract == "wasm_ready_before_handler_dispatch")
            && listener
                .get("wasm_entrypoint")
                .and_then(Value::as_str)
                .is_some_and(|entrypoint| entrypoint.contains("_onClick_"))
    }) {
        return Err(
            "Wex verify failed: artifact `runtime_adapter` is missing a lazy click listener binding."
                .to_string(),
        );
    }
    Ok(())
}

// Quality-lint function: require_runtime_adapter_dom_handle_policy.
fn require_runtime_adapter_dom_handle_policy(value: &Value) -> Result<(), String> {
    let handles = array_at_path(value, "runtime_adapter", &["dom_handle_policies"])?;
    if handles.is_empty() {
        return Err(
            "Wex verify failed: artifact `runtime_adapter` is missing DOM handle policies."
                .to_string(),
        );
    }

    let has_valid_root_handle = handles.iter().any(|handle| {
        handle
            .get("handle_id")
            .and_then(Value::as_str)
            .is_some_and(|id| !id.is_empty())
            && handle
                .get("render_node_id")
                .and_then(Value::as_u64)
                .is_some()
            && handle.get("browser_surface").and_then(Value::as_str) == Some("Element")
            && handle.get("owner").and_then(Value::as_str) == Some("ComponentInstance")
            && handle.get("lifetime").and_then(Value::as_str) == Some("component")
            && handle.get("opaque").and_then(Value::as_bool) == Some(true)
            && handle.get("exported").and_then(Value::as_bool) == Some(false)
            && handle.get("cleanup_binding").and_then(Value::as_str) == Some("component.unmount")
    });

    if !has_valid_root_handle {
        return Err(
            "Wex verify failed: artifact `runtime_adapter` has invalid DOM handle policy."
                .to_string(),
        );
    }
    Ok(())
}

// Quality-lint function: require_runtime_adapter_compact.
fn require_runtime_adapter_compact(value: &Value, component: &str) -> Result<(), String> {
    let version = u32_at_path(value, "runtime_adapter_compact", &["v"])?;
    if version != 1 {
        return Err(format!(
            "Wex verify failed: artifact `runtime_adapter_compact` version `{version}` is unsupported."
        ));
    }
    require_string_at_path(value, "runtime_adapter_compact", &["c"], component)?;
    require_bool_at_path(value, "runtime_adapter_compact", &["j"], false)?;
    require_string_at_path(
        value,
        "runtime_adapter_compact",
        &["w"],
        "defer_until_interactive",
    )?;
    require_string_array_contains_all_at_path(
        value,
        "runtime_adapter_compact",
        &["t"],
        &["pointerdown", "focusin", "click"],
    )?;
    require_string_at_path(
        value,
        "runtime_adapter_compact",
        &["r"],
        "wasm_ready_before_handler_dispatch",
    )?;

    let handles = array_at_path(value, "runtime_adapter_compact", &["h"])?;
    if !handles.iter().any(|handle| {
        handle.as_array().is_some_and(|items| {
            items
                .first()
                .and_then(Value::as_str)
                .is_some_and(|id| !id.is_empty())
                && items.get(1).and_then(Value::as_u64).is_some()
        })
    }) {
        return Err(
            "Wex verify failed: artifact `runtime_adapter_compact` is missing compact DOM handle policy."
                .to_string(),
        );
    }

    let listeners = array_at_path(value, "runtime_adapter_compact", &["l"])?;
    let has_lazy_listener = listeners.iter().any(|listener| {
        listener.as_array().is_some_and(|items| {
            items.first().and_then(Value::as_u64).is_some()
                && items.get(1).and_then(Value::as_str).is_some_and(|event| {
                    matches!(
                        event,
                        "click" | "input" | "change" | "submit" | "pointerdown" | "focusin"
                    )
                })
                && items
                    .get(2)
                    .and_then(Value::as_str)
                    .is_some_and(|entrypoint| entrypoint.contains("_on"))
        })
    });
    if !has_lazy_listener {
        return Err(
            "Wex verify failed: artifact `runtime_adapter_compact` is missing a compact lazy listener binding."
                .to_string(),
        );
    }

    if array_at_path(value, "runtime_adapter_compact", &["d"])?.is_empty() {
        return Err(
            "Wex verify failed: artifact `runtime_adapter_compact` has no compact dispatch bindings."
                .to_string(),
        );
    }
    if array_at_path(value, "runtime_adapter_compact", &["x"])?.is_empty() {
        return Err(
            "Wex verify failed: artifact `runtime_adapter_compact` has no compact cleanup bindings."
                .to_string(),
        );
    }
    Ok(())
}

// Quality-lint function: require_static_seo_head.
fn require_static_seo_head(report: &Value, html: &str) -> Result<(), String> {
    require_bool_at_path(report, "report.json", &["seo", "prerendered_html"], true)?;
    require_bool_at_path(report, "report.json", &["seo", "head_static"], true)?;
    let title = string_at_path(report, "report.json", &["seo", "title"])?;
    let lang = string_at_path(report, "report.json", &["seo", "lang"])?;
    let sitemap = string_at_path(report, "report.json", &["seo", "sitemap"])?;
    let open_graph = bool_at_path(report, "report.json", &["seo", "open_graph"])?;
    let social_preview_static =
        bool_at_path(report, "report.json", &["seo", "social_preview_static"])?;

    for required in ["<!doctype html>", "<html", "<head>", "</head><body>"] {
        if !html.contains(required) {
            return Err(format!(
                "Wex verify failed: html artifact is missing static SEO head marker `{required}`."
            ));
        }
    }
    if !html_has_tag_with_attrs(html, "meta", &[("charset", "utf-8")]) {
        return Err(
            "Wex verify failed: html artifact is missing static SEO head marker `meta charset`."
                .to_string(),
        );
    }
    if !html_has_tag_with_attrs(
        html,
        "meta",
        &[
            ("name", "viewport"),
            ("content", "width=device-width, initial-scale=1"),
        ],
    ) && !html_has_tag_with_attrs(
        html,
        "meta",
        &[
            ("name", "viewport"),
            ("content", "width=device-width,initial-scale=1"),
        ],
    ) {
        return Err(
            "Wex verify failed: html artifact is missing static SEO head marker `meta viewport`."
                .to_string(),
        );
    }

    if !html_has_tag_with_attrs(
        html,
        "html",
        &[("lang", &escape_html_attr_for_verify(&lang))],
    ) {
        return Err("Wex verify failed: html artifact SEO lang does not match report.".to_string());
    }
    if !html.contains(&format!(
        "<title>{}</title>",
        escape_html_text_for_verify(&title)
    )) {
        return Err(
            "Wex verify failed: html artifact SEO title does not match report.".to_string(),
        );
    }
    if !html_has_tag_with_attrs(
        html,
        "link",
        &[
            ("rel", "sitemap"),
            ("href", &escape_html_attr_for_verify(&sitemap)),
        ],
    ) {
        return Err(
            "Wex verify failed: html artifact SEO sitemap link does not match report.".to_string(),
        );
    }

    if open_graph {
        if !social_preview_static {
            return Err(
                "Wex verify failed: Open Graph SEO metadata must be static in the HTML head."
                    .to_string(),
            );
        }
        if !html_has_tag_with_attrs(
            html,
            "meta",
            &[
                ("property", "og:title"),
                ("content", &escape_html_attr_for_verify(&title)),
            ],
        ) {
            return Err(
                "Wex verify failed: html artifact Open Graph title does not match report."
                    .to_string(),
            );
        }
        if !html_has_tag_with_attrs(
            html,
            "meta",
            &[("property", "og:type"), ("content", "website")],
        ) {
            return Err(
                "Wex verify failed: html artifact Open Graph type is missing or unsupported."
                    .to_string(),
            );
        }
    }

    if let Some(description) =
        optional_string_at_path(report, "report.json", &["seo", "description"])?
    {
        if !html_has_tag_with_attrs(
            html,
            "meta",
            &[
                ("name", "description"),
                ("content", &escape_html_attr_for_verify(&description)),
            ],
        ) {
            return Err(
                "Wex verify failed: html artifact SEO description does not match report."
                    .to_string(),
            );
        }
    }
    if let Some(canonical) = optional_string_at_path(report, "report.json", &["seo", "canonical"])?
    {
        if !html_has_tag_with_attrs(
            html,
            "link",
            &[
                ("rel", "canonical"),
                ("href", &escape_html_attr_for_verify(&canonical)),
            ],
        ) {
            return Err(
                "Wex verify failed: html artifact SEO canonical does not match report.".to_string(),
            );
        }
    }
    if let Some(image) = optional_string_at_path(report, "report.json", &["seo", "image"])? {
        require_absolute_canonical_url("social preview image", &image)?;
        if !html_has_tag_with_attrs(
            html,
            "meta",
            &[
                ("property", "og:image"),
                ("content", &escape_html_attr_for_verify(&image)),
            ],
        ) {
            return Err(
                "Wex verify failed: html artifact Open Graph image does not match report."
                    .to_string(),
            );
        }
    }
    Ok(())
}

// Quality-lint function: html_has_tag_with_attrs.
fn html_has_tag_with_attrs(html: &str, tag: &str, attrs: &[(&str, &str)]) -> bool {
    let marker = format!("<{tag}");
    let mut remaining = html;
    while let Some(start) = remaining.find(&marker) {
        let after_start = &remaining[start + marker.len()..];
        let Some(end) = after_start.find('>') else {
            return false;
        };
        let tag_text = &after_start[..end];
        if attrs
            .iter()
            .all(|(name, value)| html_tag_text_has_attr(tag_text, name, value))
        {
            return true;
        }
        remaining = &after_start[end..];
    }
    false
}

// Quality-lint function: html_tag_text_has_attr.
fn html_tag_text_has_attr(tag_text: &str, name: &str, value: &str) -> bool {
    tag_text.contains(&format!(r#"{name}="{value}""#))
        || tag_text.contains(&format!("{name}='{value}'"))
        || (html_attr_value_can_be_unquoted(value) && tag_text.contains(&format!("{name}={value}")))
}

// Quality-lint function: html_attr_value_can_be_unquoted.
fn html_attr_value_can_be_unquoted(value: &str) -> bool {
    !value.is_empty()
        && value.chars().all(|ch| {
            ch.is_ascii_alphanumeric()
                || matches!(ch, ':' | '/' | '.' | '-' | '_' | '#' | '?' | '&' | '=')
        })
}

// Quality-lint function: require_sitemap_output.
fn require_sitemap_output(report: &Value, html_output: &str, sitemap: &str) -> Result<(), String> {
    if !sitemap.starts_with(r#"<?xml version="1.0" encoding="UTF-8"?>"#) {
        return Err("Wex verify failed: sitemap output must be an XML document.".to_string());
    }
    if !sitemap.contains(r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#) {
        return Err(
            "Wex verify failed: sitemap output must use the sitemap urlset namespace.".to_string(),
        );
    }
    let canonical = optional_string_at_path(report, "report.json", &["seo", "canonical"])?;
    if let Some(canonical) = canonical {
        let expected_tag = format!("<loc>{}</loc>", escape_html_text_for_verify(&canonical));
        if !sitemap.contains(&expected_tag) {
            return Err(format!(
                "Wex verify failed: sitemap output must contain expected canonical loc `{canonical}`."
            ));
        }
    } else if sitemap.contains("<loc>") || sitemap.contains("wex.local") {
        return Err(format!(
            "Wex verify failed: sitemap output must not invent a canonical URL for `{html_output}`."
        ));
    }
    Ok(())
}

// Quality-lint function: require_dom_handle_policy_consistency.
fn require_dom_handle_policy_consistency(
    bindings: Option<&Value>,
    report: &Value,
    runtime: Option<&Value>,
    runtime_compact: &Value,
) -> Result<(), String> {
    let report_keys = dom_handle_policy_keys_from_objects(
        report,
        "report.json",
        &["performance", "memory", "dom_handle_policy"],
    )?;
    let runtime_compact_keys = dom_handle_policy_keys_from_compact(runtime_compact)?;

    require_nonempty_dom_handle_policy("report.json", &report_keys)?;
    require_nonempty_dom_handle_policy("runtime_adapter_compact", &runtime_compact_keys)?;

    require_matching_dom_handle_policy(
        "report.json",
        &report_keys,
        "runtime_adapter_compact",
        &runtime_compact_keys,
    )?;
    if let Some(bindings) = bindings {
        let bindings_keys =
            dom_handle_policy_keys_from_objects(bindings, "bindings", &["dom_handles"])?;
        require_nonempty_dom_handle_policy("bindings", &bindings_keys)?;
        require_matching_dom_handle_policy(
            "report.json",
            &report_keys,
            "bindings",
            &bindings_keys,
        )?;
    }
    if let Some(runtime) = runtime {
        let runtime_keys = dom_handle_policy_keys_from_objects(
            runtime,
            "runtime_adapter",
            &["dom_handle_policies"],
        )?;
        require_nonempty_dom_handle_policy("runtime_adapter", &runtime_keys)?;
        require_matching_dom_handle_policy(
            "report.json",
            &report_keys,
            "runtime_adapter",
            &runtime_keys,
        )?;
    }
    Ok(())
}

// Quality-lint function: dom_handle_policy_keys_from_objects.
fn dom_handle_policy_keys_from_objects(
    value: &Value,
    artifact: &str,
    path: &[&str],
) -> Result<Vec<DomHandlePolicyKey>, String> {
    let handles = value_at_path(value, artifact, path)?.clone();
    let entries = serde_json::from_value::<Vec<DomHandlePolicyEntry>>(handles).map_err(|err| {
        format!(
            "Wex verify failed: artifact `{artifact}` DOM handle policy field `{}` is invalid: {err}.",
            path.join(".")
        )
    })?;
    let mut keys = Vec::with_capacity(entries.len());
    for entry in entries {
        if entry.handle_id.is_empty() {
            return Err(format!(
                "Wex verify failed: artifact `{artifact}` DOM handle policy field `{}.handle_id` must be a non-empty string.",
                path.join(".")
            ));
        }
        keys.push(DomHandlePolicyKey {
            handle_id: entry.handle_id,
            render_node_id: entry.render_node_id,
        });
    }
    normalize_dom_handle_policy_keys(keys)
}

// Quality-lint function: dom_handle_policy_keys_from_compact.
fn dom_handle_policy_keys_from_compact(value: &Value) -> Result<Vec<DomHandlePolicyKey>, String> {
    let handles = value_at_path(value, "runtime_adapter_compact", &["h"])?.clone();
    let entries = serde_json::from_value::<Vec<(String, u64)>>(handles).map_err(|err| {
        format!(
            "Wex verify failed: artifact `runtime_adapter_compact` DOM handle policy field `h` is invalid: {err}."
        )
    })?;
    let mut keys = Vec::with_capacity(entries.len());
    for (handle_id, render_node_id) in entries {
        if handle_id.is_empty() {
            return Err(
                "Wex verify failed: artifact `runtime_adapter_compact` DOM handle policy field `h[0]` must be a non-empty string."
                    .to_string(),
            );
        }
        keys.push(DomHandlePolicyKey {
            handle_id,
            render_node_id,
        });
    }
    normalize_dom_handle_policy_keys(keys)
}

// Quality-lint function: normalize_dom_handle_policy_keys.
fn normalize_dom_handle_policy_keys(
    mut keys: Vec<DomHandlePolicyKey>,
) -> Result<Vec<DomHandlePolicyKey>, String> {
    keys.sort();
    keys.dedup();
    Ok(keys)
}

// Quality-lint function: require_nonempty_dom_handle_policy.
fn require_nonempty_dom_handle_policy(
    artifact: &str,
    keys: &[DomHandlePolicyKey],
) -> Result<(), String> {
    if keys.is_empty() {
        return Err(format!(
            "Wex verify failed: artifact `{artifact}` has no DOM handle policy entries for strict cross-artifact consistency."
        ));
    }
    Ok(())
}

// Quality-lint function: require_matching_dom_handle_policy.
fn require_matching_dom_handle_policy(
    reference_artifact: &str,
    reference: &[DomHandlePolicyKey],
    actual_artifact: &str,
    actual: &[DomHandlePolicyKey],
) -> Result<(), String> {
    if reference != actual {
        return Err(format!(
            "Wex verify failed: artifact `{actual_artifact}` DOM handle policy does not match `{reference_artifact}`. expected {}, got {}.",
            format_dom_handle_policy_keys(reference),
            format_dom_handle_policy_keys(actual)
        ));
    }
    Ok(())
}

// Quality-lint function: format_dom_handle_policy_keys.
fn format_dom_handle_policy_keys(keys: &[DomHandlePolicyKey]) -> String {
    let values = keys
        .iter()
        .map(|key| format!("{}:{}", key.handle_id, key.render_node_id))
        .collect::<Vec<_>>()
        .join(",");
    format!("[{values}]")
}

// Quality-lint function: require_browser_host_adapter_js.
fn require_browser_host_adapter_js(text: &str, component: &str) -> Result<(), String> {
    for alternatives in [
        &[
            r#"schema_version:"wex.browser-host-adapter.v1""#,
            r#"schema_version: "wex.browser-host-adapter.v1""#,
            r#"schemaVersion = "wex.browser-host-adapter.v1""#,
            "schema_version: wex.browser-host-adapter.v1",
        ][..],
        &["core_js_required:false", "core_js_required: false"][..],
        &[
            r#"host_module:"wex_browser_host""#,
            r#"hostModule = "wex_browser_host""#,
            r#"host_module: "wex_browser_host""#,
        ][..],
    ] {
        if !alternatives.iter().any(|required| text.contains(required)) {
            return Err(format!(
                "Wex verify failed: artifact `browser_host_adapter` is missing required marker `{}`.",
                alternatives[0]
            ));
        }
    }

    for required in [
        "listener_attach",
        "wasm_ensure_ready",
        "handler_dispatch",
        "dom_apply_patch_batch",
        "listener_detach",
        "component_unmount",
        "globalThis.__WEX_BROWSER_HOST_ADAPTER__",
    ] {
        if !text.contains(required) {
            return Err(format!(
                "Wex verify failed: artifact `browser_host_adapter` is missing required marker `{required}`."
            ));
        }
    }

    if !text.contains(&format!(r#"component_name:"{component}""#))
        && !text.contains(&format!(r#"component_name: "{component}""#))
        && !text.contains(&format!(r#"componentName = "{component}""#))
    {
        return Err(format!(
            "Wex verify failed: artifact `browser_host_adapter` does not declare component `{component}`."
        ));
    }

    if text.contains("React") || text.contains("hydrateRoot") || text.contains("createApp") {
        return Err(
            "Wex verify failed: artifact `browser_host_adapter` contains framework runtime markers."
                .to_string(),
        );
    }

    Ok(())
}

// Quality-lint function: escape_html_text_for_verify.
fn escape_html_text_for_verify(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

// Quality-lint function: escape_html_attr_for_verify.
fn escape_html_attr_for_verify(value: &str) -> String {
    escape_html_text_for_verify(value).replace('"', "&quot;")
}

// Quality-lint function: reject_unsafe_report_output.
pub(super) fn reject_unsafe_report_output(output: &str) -> Result<(), String> {
    validate_artifact_output(output, "report").map_err(|_| {
        format!("Wex verify failed: report output `{output}` must stay inside the dist directory.")
    })
}

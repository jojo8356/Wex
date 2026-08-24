use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

use flate2::{write::GzEncoder, Compression};
use lightningcss::{
    printer::PrinterOptions,
    stylesheet::{MinifyOptions, ParserOptions, StyleSheet},
};
use minify_html::Cfg;
use serde_json::Value;
use wex_compiler::{
    build_wasm_plan, check_program, emit_bindings_json, emit_browser_host_adapter_js, emit_css,
    emit_deferred_css, emit_html_document_with_assets, emit_patch_buffer_compact_json,
    emit_patch_plan_json, emit_report_json, emit_runtime_adapter_compact_json,
    emit_runtime_adapter_json, emit_runtime_bootstrap_js, emit_sitemap_xml,
    emit_wasm_loading_manifest_json, lower_checked_program_to_typed_ir,
    lower_program_to_render_ir_with_typed_ir, plan_bindings, plan_browser_host_adapter_with_patch,
    plan_css, plan_html, plan_patch_from_wex_mir, plan_report, plan_runtime_adapter,
    plan_static_wasm_from_wex_mir, plan_static_wasm_loading_manifest, plan_tailwind, plan_wasm,
    plan_wasm_loading_manifest, plan_wex_mir, record_wasm_artifact_size, split_interactivity,
    validate_build_artifact_policy, validate_report_policy, BindingPlan, BrowserHostAdapterPlan,
    CssPlan, Diagnostic, HtmlDocumentAssets, HtmlPlan, OutputArtifact, PatchPlan, Program,
    ReportInputs, ReportPlan, RuntimeAdapterPlan, WasmLoadingManifest, WasmPlan,
};

use super::{
    artifact_path::validate_artifact_output,
    atomic_publish::{
        cleanup_nested_staging_dir, create_nested_staging_dir, publish_staged_files,
        stage_binary_file, stage_file_copy, stage_text_file, StagedFile,
    },
    format_wasm_error,
};

// Quality-lint const: SHARED_PROJECT_HOST_KEYED_IMPORT_INDEX.
const SHARED_PROJECT_HOST_KEYED_IMPORT_INDEX: usize = 4;
// Quality-lint const: BROTLI_BUFFER_BYTES.
const BROTLI_BUFFER_BYTES: usize = 4096;
// Quality-lint const: BROTLI_QUALITY.
const BROTLI_QUALITY: u32 = 11;
// Quality-lint const: BROTLI_LG_WINDOW.
const BROTLI_LG_WINDOW: u32 = 22;

// Quality-lint struct: BuildArtifacts.
pub(super) struct BuildArtifacts {
    pub(super) component_name: String,
    pub(super) html: HtmlPlan,
    pub(super) css: CssPlan,
    pub(super) patch: PatchPlan,
    pub(super) wasm: WasmPlan,
    pub(super) wasm_loading: WasmLoadingManifest,
    pub(super) bindings: BindingPlan,
    pub(super) runtime_adapter: RuntimeAdapterPlan,
    pub(super) browser_host_adapter: BrowserHostAdapterPlan,
    pub(super) report: ReportPlan,
}

// Quality-lint enum: BuildArtifactsError.
pub(super) enum BuildArtifactsError {
    Diagnostic(Diagnostic),
    Message(String),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
// Quality-lint enum: BuildProfile.
pub(super) enum BuildProfile {
    Dev,
    Production,
}

#[derive(Debug, Default, Clone, PartialEq, Eq)]
// Quality-lint struct: BuildOutputOverrides.
pub(super) struct BuildOutputOverrides {
    values: Vec<(OutputArtifact, String)>,
}

// Quality-lint impl block.
impl BuildOutputOverrides {
    // Quality-lint function: with_output.
    pub(super) fn with_output(
        mut self,
        artifact: OutputArtifact,
        output: impl Into<String>,
    ) -> Self {
        self.values.push((artifact, output.into()));
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
// Quality-lint enum: BuildArtifactWriteTarget.
pub(super) enum BuildArtifactWriteTarget {
    AppBuild,
    ProjectRoute { report_output: String },
}

// Quality-lint impl block.
impl BuildArtifactWriteTarget {
    // Quality-lint function: report_output.
    fn report_output(&self) -> &str {
        match self {
            Self::AppBuild => "report.json",
            Self::ProjectRoute { report_output } => report_output,
        }
    }

    // Quality-lint function: writes_sitemap.
    fn writes_sitemap(&self) -> bool {
        matches!(self, Self::AppBuild)
    }
}

// Quality-lint function: plan_build_artifacts.
pub(super) fn plan_build_artifacts(
    program: &Program,
    component_name: Option<&str>,
    source_display: &str,
    output_overrides: BuildOutputOverrides,
    configure_html: impl FnOnce(&mut HtmlPlan) -> Result<(), String>,
) -> Result<BuildArtifacts, BuildArtifactsError> {
    let checked = check_program(program).map_err(BuildArtifactsError::Diagnostic)?;
    let typed = lower_checked_program_to_typed_ir(&checked);
    let render = lower_program_to_render_ir_with_typed_ir(program, &typed).map_err(|err| {
        BuildArtifactsError::Message(format!("Wex lowering failed: {}", err.message))
    })?;
    let component =
        select_component(&render, component_name).map_err(BuildArtifactsError::Message)?;

    let mut html = plan_html(component).map_err(|err| {
        BuildArtifactsError::Message(format!("HTML planning failed: {}", err.message))
    })?;
    configure_html(&mut html).map_err(BuildArtifactsError::Message)?;
    let css = plan_css(component).map_err(|err| {
        BuildArtifactsError::Message(format!("CSS planning failed: {}", err.message))
    })?;
    let mir = plan_wex_mir(component).map_err(|err| {
        BuildArtifactsError::Message(format!("WexMIR planning failed: {}", err.message))
    })?;
    let patch = plan_patch_from_wex_mir(&mir);
    let wasm = if mir.handlers.is_empty() {
        plan_static_wasm_from_wex_mir(&mir)
    } else {
        plan_wasm(component).map_err(|err| BuildArtifactsError::Message(format_wasm_error(err)))?
    };
    let wasm_loading = if wasm.handlers.is_empty() {
        plan_static_wasm_loading_manifest(&wasm.component_name)
    } else {
        plan_wasm_loading_manifest(&wasm)
    };
    let bindings = plan_bindings(component, &wasm).map_err(|err| {
        BuildArtifactsError::Message(format!("Binding planning failed: {}", err.message))
    })?;
    let runtime_adapter = plan_runtime_adapter(&bindings, &patch, &wasm_loading);
    let browser_host_adapter = plan_browser_host_adapter_with_patch(&runtime_adapter, &patch);
    let tailwind = plan_tailwind(component).map_err(|err| {
        BuildArtifactsError::Message(format!("Tailwind planning failed: {}", err.message))
    })?;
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
        source: source_display,
    })
    .map_err(|err| {
        BuildArtifactsError::Message(format!("Report planning failed: {}", err.message))
    })?;
    apply_output_overrides(&mut report, output_overrides);

    validate_report_policy(&report).map_err(|err| BuildArtifactsError::Message(err.message))?;

    Ok(BuildArtifacts {
        component_name: component.name.clone(),
        html,
        css,
        patch,
        wasm,
        wasm_loading,
        bindings,
        runtime_adapter,
        browser_host_adapter,
        report,
    })
}

// Quality-lint function: finalize_and_write_build_artifacts.
pub(super) fn finalize_and_write_build_artifacts(
    artifacts: &mut BuildArtifacts,
    out_dir: &Path,
    wasm_build_dir: &Path,
    write_target: &BuildArtifactWriteTarget,
    profile: BuildProfile,
    validate_final_report: impl FnOnce(&ReportPlan) -> Result<(), String>,
) -> Result<(), String> {
    let wasm_artifact = build_and_measure_wasm_artifact(artifacts, wasm_build_dir)?;
    validate_final_report(&artifacts.report)?;
    apply_shared_host_output(&mut artifacts.report, write_target, profile);
    apply_shared_host_capabilities(&mut artifacts.browser_host_adapter, write_target, profile);
    let mut pruned_outputs = apply_build_profile_outputs(&mut artifacts.report, profile);
    apply_empty_css_output(artifacts, profile, &mut pruned_outputs);
    apply_direct_host_manifest_pruning(artifacts, profile, &mut pruned_outputs);
    apply_fused_manifest_output(&mut artifacts.report, profile, &mut pruned_outputs);
    write_build_artifacts_transactionally(
        out_dir,
        artifacts,
        write_target,
        profile,
        &pruned_outputs,
        wasm_artifact.as_deref(),
    )
}

// Quality-lint function: build_and_measure_wasm_artifact.
fn build_and_measure_wasm_artifact(
    artifacts: &mut BuildArtifacts,
    wasm_build_dir: &Path,
) -> Result<Option<PathBuf>, String> {
    if artifacts.report.outputs.wasm.is_empty() {
        validate_build_artifact_policy(&artifacts.report, false).map_err(|err| err.message)?;
        return Ok(None);
    }

    let wasm_output =
        build_wasm_plan(&artifacts.wasm, wasm_build_dir).map_err(format_wasm_error)?;
    let wasm_bytes = fs::metadata(&wasm_output.wasm_path)
        .map_err(|err| format!("Cannot read Wasm output metadata: {err}"))?
        .len();
    record_wasm_artifact_size(&mut artifacts.report, wasm_bytes);
    validate_build_artifact_policy(&artifacts.report, true).map_err(|err| err.message)?;
    Ok(Some(wasm_output.wasm_path))
}

// Quality-lint function: write_build_artifacts_transactionally.
fn write_build_artifacts_transactionally(
    out_dir: &Path,
    artifacts: &BuildArtifacts,
    write_target: &BuildArtifactWriteTarget,
    profile: BuildProfile,
    pruned_outputs: &[String],
    wasm_artifact: Option<&Path>,
) -> Result<(), String> {
    let staging_dir = create_nested_staging_dir(out_dir, ".wex-artifact-staging")?;
    let result = (|| {
        let mut staged = Vec::new();
        stage_artifact(
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.html,
            profile_html_artifact(profile, emit_profile_html_document(artifacts, profile)),
            "HTML",
        )?;
        if write_target.writes_sitemap() {
            stage_artifact(
                &staging_dir,
                &mut staged,
                &artifacts.report.outputs.sitemap,
                emit_sitemap_xml(&artifacts.html, &artifacts.report.outputs.html),
                "sitemap",
            )?;
        }
        stage_optional_artifact(
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.css,
            profile_css_artifact(profile, emit_css(&artifacts.css)),
            "CSS",
        )?;
        stage_profile_artifact(
            profile,
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.deferred_css,
            emit_deferred_css(&artifacts.css),
            "deferred CSS",
        )?;
        stage_profile_artifact(
            profile,
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.bindings,
            emit_bindings_json(&artifacts.bindings),
            "bindings",
        )?;
        stage_profile_artifact(
            profile,
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.patch_plan,
            emit_patch_plan_json(&artifacts.patch),
            "patch plan",
        )?;
        stage_optional_artifact(
            &staging_dir,
            &mut staged,
            &patch_buffer_artifact_output(artifacts),
            emit_patch_buffer_compact_json(&artifacts.patch),
            "compact patch buffer",
        )?;
        stage_optional_file_artifact(
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.wasm,
            wasm_artifact,
            "Wasm",
        )?;
        stage_optional_profile_artifact(
            profile,
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.wasm_loading_manifest,
            emit_wasm_loading_manifest_json(&artifacts.wasm_loading),
            "Wasm loading manifest",
        )?;
        stage_optional_profile_artifact(
            profile,
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.runtime_adapter,
            emit_runtime_adapter_json(&artifacts.runtime_adapter),
            "runtime adapter",
        )?;
        stage_optional_artifact(
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.runtime_adapter_compact,
            emit_runtime_manifest_artifact(profile, artifacts)?,
            "compact runtime adapter",
        )?;
        stage_optional_artifact(
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.browser_host_adapter,
            profile_js_artifact(
                profile,
                emit_browser_host_adapter_js(&artifacts.browser_host_adapter),
            ),
            "browser host adapter",
        )?;
        stage_optional_artifact(
            &staging_dir,
            &mut staged,
            &runtime_bootstrap_artifact_output(artifacts, profile),
            profile_js_artifact(profile, emit_runtime_bootstrap_js()),
            "runtime bootstrap",
        )?;
        stage_artifact(
            &staging_dir,
            &mut staged,
            write_target.report_output(),
            emit_report_json(&artifacts.report),
            "report",
        )?;
        stage_production_compressed_artifacts(profile, &staging_dir, &mut staged)?;
        publish_staged_files(out_dir, &staging_dir, staged, "artifact")?;
        remove_pruned_profile_outputs(out_dir, pruned_outputs)
    })();
    match result {
        Ok(()) => {
            cleanup_nested_staging_dir(&staging_dir);
            Ok(())
        }
        Err(err) => {
            cleanup_nested_staging_dir(&staging_dir);
            Err(err)
        }
    }
}

// Quality-lint function: profile_html_artifact.
fn profile_html_artifact(profile: BuildProfile, html: String) -> String {
    match profile {
        BuildProfile::Dev => html,
        BuildProfile::Production => minify_html(&html),
    }
}

// Quality-lint function: profile_css_artifact.
fn profile_css_artifact(profile: BuildProfile, css: String) -> String {
    match profile {
        BuildProfile::Dev => css,
        BuildProfile::Production => minify_css(&css),
    }
}

// Quality-lint function: profile_js_artifact.
fn profile_js_artifact(profile: BuildProfile, js: String) -> String {
    match profile {
        BuildProfile::Dev => js,
        BuildProfile::Production => minify_generated_js(&js),
    }
}

// Quality-lint function: minify_html.
fn minify_html(html: &str) -> String {
    let cfg = Cfg {
        keep_closing_tags: true,
        keep_html_and_head_opening_tags: true,
        minify_css: true,
        minify_js: false,
        preserve_brace_template_syntax: true,
        ..Cfg::new()
    };
    String::from_utf8(minify_html::minify(html.as_bytes(), &cfg))
        .unwrap_or_else(|_| html.to_string())
}

// Quality-lint function: minify_generated_js.
fn minify_generated_js(js: &str) -> String {
    js.lines()
        .filter(|line| !line.trim_start().starts_with("//"))
        .map(str::trim)
        .collect::<String>()
}

// Quality-lint function: minify_css.
fn minify_css(css: &str) -> String {
    minify_css_with_lightning(css).unwrap_or_else(|| minify_css_lossless_whitespace(css))
}

// Quality-lint function: minify_css_with_lightning.
fn minify_css_with_lightning(css: &str) -> Option<String> {
    let mut stylesheet = StyleSheet::parse(css, ParserOptions::default()).ok()?;
    stylesheet.minify(MinifyOptions::default()).ok()?;
    stylesheet
        .to_css(PrinterOptions {
            minify: true,
            ..PrinterOptions::default()
        })
        .ok()
        .map(|result| result.code)
}

// Quality-lint function: minify_css_lossless_whitespace.
fn minify_css_lossless_whitespace(css: &str) -> String {
    let mut minified = String::new();
    let mut pending_space = false;
    for ch in css.chars() {
        if ch.is_whitespace() {
            pending_space = true;
            continue;
        }
        if pending_space && should_keep_css_space(minified.chars().last(), ch) {
            minified.push(' ');
        }
        minified.push(ch);
        pending_space = false;
    }
    minified.replace(";}", "}")
}

// Quality-lint function: should_keep_css_space.
fn should_keep_css_space(previous: Option<char>, next: char) -> bool {
    previous.is_some_and(|previous| {
        (previous.is_ascii_alphanumeric() || previous == '-' || previous == '_')
            && (next.is_ascii_alphanumeric() || next == '-' || next == '_')
    })
}

// Quality-lint function: apply_shared_host_output.
fn apply_shared_host_output(
    report: &mut ReportPlan,
    write_target: &BuildArtifactWriteTarget,
    profile: BuildProfile,
) {
    if profile != BuildProfile::Production || report.outputs.browser_host_adapter.is_empty() {
        return;
    }
    report.outputs.browser_host_adapter = match write_target {
        BuildArtifactWriteTarget::AppBuild => "wex.host.js".to_string(),
        BuildArtifactWriteTarget::ProjectRoute { .. } => "assets/wex.host.js".to_string(),
    };
}

// Quality-lint function: apply_shared_host_capabilities.
fn apply_shared_host_capabilities(
    adapter: &mut BrowserHostAdapterPlan,
    write_target: &BuildArtifactWriteTarget,
    profile: BuildProfile,
) {
    if profile != BuildProfile::Production
        || !matches!(write_target, BuildArtifactWriteTarget::ProjectRoute { .. })
    {
        return;
    }
    adapter.component_name = "wex".to_string();
    adapter.direct_host = None;
    adapter.keyed_list_patch_required = true;
    adapter.wasm_memory_payload_required = true;
    if !adapter
        .imports
        .iter()
        .any(|import| import.name == "dom_apply_keyed_list_patch")
    {
        adapter.imports.insert(
            SHARED_PROJECT_HOST_KEYED_IMPORT_INDEX,
            wex_compiler::BrowserHostImportPlan {
                name: "dom_apply_keyed_list_patch".to_string(),
                params: vec![
                    "render_node_id:u32".to_string(),
                    "key_type_id:u32".to_string(),
                    "payload_ptr:u32".to_string(),
                    "payload_len:u32".to_string(),
                ],
            },
        );
    }
}

// Quality-lint function: apply_build_profile_outputs.
fn apply_build_profile_outputs(report: &mut ReportPlan, profile: BuildProfile) -> Vec<String> {
    if profile == BuildProfile::Dev {
        return Vec::new();
    }
    let pruned_outputs = [
        report.outputs.deferred_css.clone(),
        report.outputs.bindings.clone(),
        report.outputs.patch_plan.clone(),
        report.outputs.wasm_loading_manifest.clone(),
        report.outputs.runtime_adapter.clone(),
    ]
    .into_iter()
    .filter(|output| !output.is_empty())
    .collect::<Vec<_>>();
    report.outputs.deferred_css.clear();
    report.outputs.bindings.clear();
    report.outputs.patch_plan.clear();
    report.outputs.wasm_loading_manifest.clear();
    report.outputs.runtime_adapter.clear();
    pruned_outputs
}

// Quality-lint function: apply_empty_css_output.
fn apply_empty_css_output(
    artifacts: &mut BuildArtifacts,
    profile: BuildProfile,
    pruned_outputs: &mut Vec<String>,
) {
    if profile != BuildProfile::Production || !emit_css(&artifacts.css).trim().is_empty() {
        return;
    }
    push_pruned_output(pruned_outputs, &artifacts.report.outputs.css);
    artifacts.report.outputs.css.clear();
    artifacts.report.performance.initial_transfer.css_bytes = 0;
    artifacts
        .report
        .performance
        .initial_transfer
        .critical_css_bytes = 0;
    artifacts
        .report
        .performance
        .loading
        .render_blocking_css_bytes = 0;
}

// Quality-lint function: apply_direct_host_manifest_pruning.
fn apply_direct_host_manifest_pruning(
    artifacts: &mut BuildArtifacts,
    profile: BuildProfile,
    pruned_outputs: &mut Vec<String>,
) {
    if profile != BuildProfile::Production || artifacts.browser_host_adapter.direct_host.is_none() {
        return;
    }
    push_pruned_output(
        pruned_outputs,
        &artifacts.report.outputs.patch_buffer_compact,
    );
    artifacts.report.outputs.patch_buffer_compact =
        artifacts.report.outputs.runtime_adapter_compact.clone();
}

// Quality-lint function: apply_fused_manifest_output.
fn apply_fused_manifest_output(
    report: &mut ReportPlan,
    profile: BuildProfile,
    pruned_outputs: &mut Vec<String>,
) {
    if profile != BuildProfile::Production
        || report.outputs.runtime_adapter_compact.is_empty()
        || report.outputs.patch_buffer_compact.is_empty()
    {
        return;
    }
    if report.outputs.runtime_adapter_compact == report.outputs.patch_buffer_compact {
        return;
    }
    push_pruned_output(pruned_outputs, &report.outputs.patch_buffer_compact);
    report.outputs.patch_buffer_compact = report.outputs.runtime_adapter_compact.clone();
}

// Quality-lint function: push_pruned_output.
fn push_pruned_output(pruned_outputs: &mut Vec<String>, output: &str) {
    if !output.is_empty() && !pruned_outputs.iter().any(|existing| existing == output) {
        pruned_outputs.push(output.to_string());
    }
}

// Quality-lint function: remove_pruned_profile_outputs.
fn remove_pruned_profile_outputs(out_dir: &Path, pruned_outputs: &[String]) -> Result<(), String> {
    for output in pruned_outputs {
        validate_artifact_output(output, "pruned production artifact")?;
        let path = out_dir.join(output);
        if path.is_file() {
            fs::remove_file(&path).map_err(|err| {
                format!(
                    "Cannot remove pruned production artifact `{}`: {err}",
                    path.display()
                )
            })?;
        }
    }
    Ok(())
}

// Quality-lint function: emit_build_html_document.
fn emit_build_html_document(artifacts: &BuildArtifacts) -> String {
    let html_output = &artifacts.report.outputs.html;
    let assets = HtmlDocumentAssets {
        stylesheet_href: relative_artifact_url(html_output, &artifacts.report.outputs.css),
        host_adapter_src: relative_artifact_url(
            html_output,
            &artifacts.report.outputs.browser_host_adapter,
        ),
        runtime_bootstrap_src: relative_artifact_url(
            html_output,
            &runtime_bootstrap_output(&artifacts.report.outputs.browser_host_adapter),
        ),
        runtime_adapter_src: relative_artifact_url(
            html_output,
            &artifacts.report.outputs.runtime_adapter_compact,
        ),
        patch_buffer_src: relative_artifact_url(
            html_output,
            &artifacts.report.outputs.patch_buffer_compact,
        ),
        wasm_src: relative_artifact_url(html_output, &artifacts.report.outputs.wasm),
    };
    emit_html_document_with_assets(&artifacts.html, &assets)
}

// Quality-lint function: emit_profile_html_document.
fn emit_profile_html_document(artifacts: &BuildArtifacts, profile: BuildProfile) -> String {
    let html = emit_build_html_document(artifacts);
    if !should_inline_runtime_bootstrap(artifacts, profile) {
        return html;
    }
    inline_runtime_bootstrap(
        html,
        profile_js_artifact(profile, emit_runtime_bootstrap_js()),
    )
}

// Quality-lint function: should_inline_runtime_bootstrap.
fn should_inline_runtime_bootstrap(artifacts: &BuildArtifacts, profile: BuildProfile) -> bool {
    profile == BuildProfile::Production && artifacts.browser_host_adapter.direct_host.is_some()
}

// Quality-lint function: inline_runtime_bootstrap.
fn inline_runtime_bootstrap(html: String, bootstrap_js: String) -> String {
    let Some(script_start) = html.find("<script type=\"module\" src=") else {
        return html;
    };
    let Some(relative_end) = html[script_start..].find("</script>") else {
        return html;
    };
    let script_end = script_start + relative_end + "</script>".len();
    let original = &html[script_start..script_end];
    let Some(src_start) = original.find(" src=\"") else {
        return html;
    };
    let src_value_start = src_start + " src=\"".len();
    let Some(src_value_end_offset) = original[src_value_start..].find('"') else {
        return html;
    };
    let src_attr_end = src_value_start + src_value_end_offset + 1;
    let remaining_attrs = &original[src_attr_end..original.len() - "</script>".len()];
    let mut replacement = String::new();
    replacement.push_str(&original[..src_start]);
    replacement.push_str(remaining_attrs.strip_suffix('>').unwrap_or(remaining_attrs));
    replacement.push('>');
    replacement.push_str(&bootstrap_js);
    replacement.push_str("</script>");
    html.replacen(original, &replacement, 1)
}

// Quality-lint function: runtime_bootstrap_output.
fn runtime_bootstrap_output(host_adapter_output: &str) -> String {
    if host_adapter_output.is_empty() {
        return String::new();
    }
    host_adapter_output.replace(".host.js", ".bootstrap.js")
}

// Quality-lint function: runtime_bootstrap_artifact_output.
fn runtime_bootstrap_artifact_output(artifacts: &BuildArtifacts, profile: BuildProfile) -> String {
    if should_inline_runtime_bootstrap(artifacts, profile) {
        return String::new();
    }
    runtime_bootstrap_output(&artifacts.report.outputs.browser_host_adapter)
}

// Quality-lint function: patch_buffer_artifact_output.
fn patch_buffer_artifact_output(artifacts: &BuildArtifacts) -> String {
    if !artifacts.report.outputs.patch_buffer_compact.is_empty()
        && artifacts.report.outputs.patch_buffer_compact
            == artifacts.report.outputs.runtime_adapter_compact
    {
        return String::new();
    }
    artifacts.report.outputs.patch_buffer_compact.clone()
}

// Quality-lint function: emit_runtime_manifest_artifact.
fn emit_runtime_manifest_artifact(
    profile: BuildProfile,
    artifacts: &BuildArtifacts,
) -> Result<String, String> {
    let runtime = emit_runtime_adapter_compact_json(&artifacts.runtime_adapter);
    if profile != BuildProfile::Production
        || artifacts.report.outputs.runtime_adapter_compact
            != artifacts.report.outputs.patch_buffer_compact
    {
        return Ok(runtime);
    }
    let patch = emit_patch_buffer_compact_json(&artifacts.patch);
    fuse_runtime_and_patch_manifest(&runtime, &patch)
}

// Quality-lint function: fuse_runtime_and_patch_manifest.
fn fuse_runtime_and_patch_manifest(runtime: &str, patch: &str) -> Result<String, String> {
    let mut runtime_value = serde_json::from_str::<Value>(runtime)
        .map_err(|err| format!("Cannot parse compact runtime manifest: {err}"))?;
    let patch_value = serde_json::from_str::<Value>(patch)
        .map_err(|err| format!("Cannot parse compact patch manifest: {err}"))?;
    let runtime_object = runtime_value
        .as_object_mut()
        .ok_or_else(|| "Compact runtime manifest must be a JSON object.".to_string())?;
    if let Some(buffers) = patch_value.get("b") {
        runtime_object.insert("b".to_string(), buffers.clone());
    }
    if let Some(keyed_lists) = patch_value.get("k") {
        runtime_object.insert("pk".to_string(), keyed_lists.clone());
    }
    serde_json::to_string(&runtime_value)
        .map_err(|err| format!("Cannot serialize fused runtime manifest: {err}"))
}

// Quality-lint function: relative_artifact_url.
fn relative_artifact_url(html_output: &str, artifact_output: &str) -> Option<String> {
    if artifact_output.is_empty() {
        return None;
    }
    let html_parent = Path::new(html_output)
        .parent()
        .unwrap_or_else(|| Path::new(""));
    let mut url = String::new();
    for _ in html_parent.components() {
        if !url.is_empty() {
            url.push('/');
        }
        url.push_str("..");
    }
    if !url.is_empty() {
        url.push('/');
    }
    url.push_str(&artifact_output.replace('\\', "/"));
    Some(if url.starts_with('.') {
        url
    } else {
        format!("./{url}")
    })
}

// Quality-lint function: apply_output_overrides.
fn apply_output_overrides(report: &mut ReportPlan, overrides: BuildOutputOverrides) {
    for (artifact, value) in overrides.values {
        let target = report.outputs.get_mut(artifact);
        if is_optional_wasm_output(artifact) && target.is_empty() {
            continue;
        }
        *target = value;
    }
}

// Quality-lint function: is_optional_wasm_output.
fn is_optional_wasm_output(artifact: OutputArtifact) -> bool {
    matches!(
        artifact,
        OutputArtifact::Wasm
            | OutputArtifact::WasmLoadingManifest
            | OutputArtifact::RuntimeAdapter
            | OutputArtifact::RuntimeAdapterCompact
            | OutputArtifact::BrowserHostAdapter
    )
}

// Quality-lint function: stage_optional_artifact.
fn stage_optional_artifact(
    staging_dir: &Path,
    staged: &mut Vec<StagedFile>,
    output: &str,
    contents: String,
    label: &str,
) -> Result<(), String> {
    if output.is_empty() {
        return Ok(());
    }
    stage_artifact(staging_dir, staged, output, contents, label)
}

// Quality-lint function: stage_profile_artifact.
fn stage_profile_artifact(
    profile: BuildProfile,
    staging_dir: &Path,
    staged: &mut Vec<StagedFile>,
    output: &str,
    contents: String,
    label: &str,
) -> Result<(), String> {
    if profile == BuildProfile::Production {
        return Ok(());
    }
    stage_artifact(staging_dir, staged, output, contents, label)
}

// Quality-lint function: stage_optional_profile_artifact.
fn stage_optional_profile_artifact(
    profile: BuildProfile,
    staging_dir: &Path,
    staged: &mut Vec<StagedFile>,
    output: &str,
    contents: String,
    label: &str,
) -> Result<(), String> {
    if profile == BuildProfile::Production {
        return Ok(());
    }
    stage_optional_artifact(staging_dir, staged, output, contents, label)
}

// Quality-lint function: stage_artifact.
fn stage_artifact(
    staging_dir: &Path,
    staged: &mut Vec<StagedFile>,
    relative_path: &str,
    contents: String,
    label: &str,
) -> Result<(), String> {
    stage_text_file(staging_dir, staged, relative_path, contents, label)
}

// Quality-lint function: stage_production_compressed_artifacts.
fn stage_production_compressed_artifacts(
    profile: BuildProfile,
    staging_dir: &Path,
    staged: &mut Vec<StagedFile>,
) -> Result<(), String> {
    if profile != BuildProfile::Production {
        return Ok(());
    }
    let originals = staged
        .iter()
        .filter(|file| should_precompress_artifact(&file.relative_path))
        .map(|file| (file.relative_path.clone(), file.staged_path.clone()))
        .collect::<Vec<_>>();
    for (relative_path, staged_path) in originals {
        let bytes = fs::read(&staged_path).map_err(|err| {
            format!(
                "Cannot read staged artifact `{}` before compression: {err}",
                staged_path.display()
            )
        })?;
        let gzip = gzip_bytes(&bytes)?;
        stage_binary_file(
            staging_dir,
            staged,
            &format!("{relative_path}.gz"),
            &gzip,
            "gzip compressed artifact",
        )?;
        let brotli = brotli_bytes(&bytes)?;
        stage_binary_file(
            staging_dir,
            staged,
            &format!("{relative_path}.br"),
            &brotli,
            "Brotli compressed artifact",
        )?;
    }
    Ok(())
}

// Quality-lint function: should_precompress_artifact.
fn should_precompress_artifact(relative_path: &str) -> bool {
    let lower = relative_path.to_ascii_lowercase();
    !lower.ends_with(".gz")
        && !lower.ends_with(".br")
        && [".html", ".css", ".js", ".json", ".wasm", ".xml"]
            .iter()
            .any(|suffix| lower.ends_with(suffix))
}

// Quality-lint function: gzip_bytes.
fn gzip_bytes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut encoder = GzEncoder::new(Vec::new(), Compression::best());
    encoder
        .write_all(bytes)
        .map_err(|err| format!("Cannot gzip artifact: {err}"))?;
    encoder
        .finish()
        .map_err(|err| format!("Cannot finalize gzip artifact: {err}"))
}

// Quality-lint function: brotli_bytes.
fn brotli_bytes(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let mut output = Vec::new();
    {
        let mut writer = brotli::CompressorWriter::new(
            &mut output,
            BROTLI_BUFFER_BYTES,
            BROTLI_QUALITY,
            BROTLI_LG_WINDOW,
        );
        writer
            .write_all(bytes)
            .map_err(|err| format!("Cannot Brotli-compress artifact: {err}"))?;
    }
    Ok(output)
}

// Quality-lint function: stage_optional_file_artifact.
fn stage_optional_file_artifact(
    staging_dir: &Path,
    staged: &mut Vec<StagedFile>,
    output: &str,
    source: Option<&Path>,
    label: &str,
) -> Result<(), String> {
    if output.is_empty() {
        return Ok(());
    }
    let source =
        source.ok_or_else(|| format!("Cannot stage {label} output: source is missing."))?;
    stage_file_copy(staging_dir, staged, output, source, label)
}

// Quality-lint function: select_component.
fn select_component<'a>(
    render: &'a wex_compiler::RenderProgram,
    component_name: Option<&str>,
) -> Result<&'a wex_compiler::RenderComponent, String> {
    if let Some(component_name) = component_name {
        return render
            .components
            .iter()
            .find(|component| component.name == component_name)
            .ok_or_else(|| format!("Wex build failed: component `{component_name}` not found."));
    }

    render
        .components
        .first()
        .ok_or_else(|| "Wex build failed: no component found.".to_string())
}

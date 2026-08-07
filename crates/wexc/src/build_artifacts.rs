use std::{
    fs,
    path::{Path, PathBuf},
};

use lightningcss::{
    printer::PrinterOptions,
    stylesheet::{MinifyOptions, ParserOptions, StyleSheet},
};
use minify_html::Cfg;
use wex_compiler::{
    build_wasm_plan, check_program, emit_bindings_json, emit_browser_host_adapter_js, emit_css,
    emit_deferred_css, emit_html_document_with_assets, emit_patch_buffer_compact_json,
    emit_patch_plan_json, emit_report_json, emit_runtime_adapter_compact_json,
    emit_runtime_adapter_json, emit_sitemap_xml, emit_wasm_loading_manifest_json,
    lower_checked_program_to_typed_ir, lower_program_to_render_ir_with_typed_ir, plan_bindings,
    plan_browser_host_adapter, plan_css, plan_html, plan_patch_from_wex_mir, plan_report,
    plan_runtime_adapter, plan_static_wasm_from_wex_mir, plan_static_wasm_loading_manifest,
    plan_tailwind, plan_wasm, plan_wasm_loading_manifest, plan_wex_mir, record_wasm_artifact_size,
    split_interactivity, validate_build_artifact_policy, validate_report_policy, BindingPlan,
    BrowserHostAdapterPlan, CssPlan, Diagnostic, HtmlDocumentAssets, HtmlPlan, OutputArtifact,
    PatchPlan, Program, ReportInputs, ReportPlan, RuntimeAdapterPlan, WasmLoadingManifest,
    WasmPlan,
};

use super::{
    artifact_path::validate_artifact_output,
    atomic_publish::{
        cleanup_nested_staging_dir, create_nested_staging_dir, publish_staged_files,
        stage_file_copy, stage_text_file, StagedFile,
    },
    format_wasm_error,
};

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
    let browser_host_adapter = plan_browser_host_adapter(&runtime_adapter);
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
    let pruned_outputs = apply_build_profile_outputs(&mut artifacts.report, profile);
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
            profile_html_artifact(profile, emit_build_html_document(artifacts)),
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
        stage_artifact(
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
        stage_artifact(
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.patch_buffer_compact,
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
            emit_runtime_adapter_compact_json(&artifacts.runtime_adapter),
            "compact runtime adapter",
        )?;
        stage_optional_artifact(
            &staging_dir,
            &mut staged,
            &artifacts.report.outputs.browser_host_adapter,
            emit_browser_host_adapter_js(&artifacts.browser_host_adapter),
            "browser host adapter",
        )?;
        stage_artifact(
            &staging_dir,
            &mut staged,
            write_target.report_output(),
            emit_report_json(&artifacts.report),
            "report",
        )?;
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
        wasm_src: relative_artifact_url(html_output, &artifacts.report.outputs.wasm),
    };
    emit_html_document_with_assets(&artifacts.html, &assets)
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

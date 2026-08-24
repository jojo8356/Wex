mod artifact_path;
mod atomic_publish;
mod benchmark_browser_verify;
mod benchmark_harness;
mod benchmark_run;
mod benchmark_runner_scripts;
mod build_artifacts;
mod build_project;
mod json_escape;
mod json_path;
mod package;
mod project_outputs;
mod quality_lint;
mod report_verify;
mod serve;
mod verify;

use std::{
    collections::HashSet,
    env, fs,
    path::{Path, PathBuf},
    process,
};

use benchmark_browser_verify::run_benchmark_browser_verify;
use benchmark_harness::run_benchmark_harness;
use benchmark_run::{run_benchmark_plan, run_benchmark_run};
use build_artifacts::{
    finalize_and_write_build_artifacts, plan_build_artifacts, BuildArtifactWriteTarget,
    BuildArtifactsError, BuildOutputOverrides, BuildProfile,
};
use build_project::run_build_project;
use json_escape::escape_json_string;
use json_path::{
    array_at_path, bool_at_path, optional_string_at_path, require_bool_at_path,
    require_string_at_path, string_at_path, u32_at_path, u64_at_path, value_at_path,
};
use package::{
    run_package_add, run_package_init, run_package_install, run_package_run, try_run_package_script,
};
use quality_lint::run_quality_lint;
use serve::run_serve;
use verify::{extract_outputs_from_report, parse_json_artifact, required_outputs, run_verify};
use wex_compiler::{
    build_name_graph, check_program, emit_ast_json, emit_bindings_json,
    emit_browser_host_adapter_js, emit_css_plan_json, emit_hir_json, emit_html_plan_json,
    emit_name_graph_json, emit_patch_plan_json, emit_render_ir_json, emit_report_json,
    emit_runtime_adapter_json, emit_schema_boundary_plan_json, emit_schema_graph_json,
    emit_tokens_json, emit_typed_ir_json, emit_wasm_plan_json, emit_wex_mir_json, lex_source,
    lower_checked_program_to_typed_ir, lower_program_to_hir,
    lower_program_to_render_ir_with_typed_ir, parse_source, plan_bindings,
    plan_browser_host_adapter_with_patch, plan_css, plan_html, plan_patch_from_wex_mir,
    plan_report, plan_runtime_adapter, plan_schema_boundary, plan_static_wasm_from_wex_mir,
    plan_static_wasm_loading_manifest, plan_tailwind, plan_wasm, plan_wasm_loading_manifest,
    plan_wex_mir, split_interactivity, validate_critical_css_budget,
    validate_host_boundary_call_budget, validate_initial_transfer_budget,
    validate_wasm_size_budget, CheckedAttributeValue, Diagnostic, Item, Program, RenderComponent,
    RenderNode, RenderNodeKind, ReportInputs, SourceFile, SourceSpan,
};

// Quality-lint function: main.
fn main() {
    if let Err(err) = run(env::args().skip(1).collect()) {
        eprintln!("{err}");
        process::exit(1);
    }
}

// Quality-lint function: run.
fn run(args: Vec<String>) -> Result<(), String> {
    let Some(first) = args.first() else {
        print_diagnostic(&Diagnostic::missing_input());
        return Err("Compilation aborted.".to_string());
    };

    if first == "build" {
        return run_build(&args[1..]);
    }
    if first == "build-project" {
        return run_build_project(&args[1..]);
    }
    if first == "init" {
        return run_package_init(&args[1..]);
    }
    if first == "add" {
        return run_package_add(&args[1..]);
    }
    if first == "install" {
        return run_package_install(&args[1..]);
    }
    if first == "run" {
        return run_package_run(&args[1..]);
    }
    if first == "benchmark-plan" {
        return run_benchmark_plan(&args[1..]);
    }
    if first == "benchmark-run" {
        return run_benchmark_run(&args[1..]);
    }
    if first == "benchmark-harness" {
        return run_benchmark_harness(&args[1..]);
    }
    if first == "benchmark-browser-verify" {
        return run_benchmark_browser_verify(&args[1..]);
    }
    if first == "inspect" {
        return run_inspect(&args[1..]);
    }
    if first == "tree" || first == "three" {
        return run_tree(&args[1..]);
    }
    if first == "verify" {
        return run_verify(&args[1..]);
    }
    if first == "serve" {
        return run_serve(&args[1..]);
    }
    if first == "quality-lint" {
        return run_quality_lint(&args[1..]);
    }
    if try_run_package_script(first, &args[1..])? {
        return Ok(());
    }

    run_debug_check(&args)
}

// Quality-lint function: run_inspect.
fn run_inspect(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc inspect --emit <tokens|ast|hir|name-graph|schemas|schema-boundary|typed-ir|render-ir|wex-mir|patch-plan|runtime-adapter|browser-host-adapter|html-plan|css-plan|wasm-plan|bindings|report> [--component <Name>] <path-to-file.wex>";
    let mut emit = None;
    let mut component_name = None;
    let mut source_path = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--emit" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                emit = Some(value.as_str());
                index += 2;
            }
            "--component" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                component_name = Some(value.as_str());
                index += 2;
            }
            value if value.starts_with("--") => return Err(usage.to_string()),
            value => {
                if source_path.is_some() {
                    return Err(usage.to_string());
                }
                source_path = Some(Path::new(value).to_path_buf());
                index += 1;
            }
        }
    }

    let emit = emit.ok_or_else(|| usage.to_string())?;
    let source_path = source_path.ok_or_else(|| usage.to_string())?;
    let source_text = fs::read_to_string(&source_path).map_err(|err| {
        print_diagnostic(&Diagnostic::file_not_found(
            source_path.display().to_string(),
            err,
        ));
        "Compilation aborted.".to_string()
    })?;
    let source = SourceFile::new(source_path.display().to_string(), source_text);

    match emit {
        "tokens" => {
            let tokens = lex_source(&source).map_err(|diagnostic| {
                print_diagnostic(&diagnostic);
                "Compilation aborted.".to_string()
            })?;
            println!("{}", emit_tokens_json(&tokens));
            Ok(())
        }
        "ast" => {
            let program = parse_or_abort(&source)?;
            println!("{}", emit_ast_json(&program));
            Ok(())
        }
        "hir" => {
            let program = parse_or_abort(&source)?;
            println!("{}", emit_hir_json(&lower_program_to_hir(&program)));
            Ok(())
        }
        "name-graph" => {
            let program = parse_or_abort(&source)?;
            let hir = lower_program_to_hir(&program);
            println!("{}", emit_name_graph_json(&build_name_graph(&hir)));
            Ok(())
        }
        "schemas" => {
            let program = parse_or_abort(&source)?;
            let hir = lower_program_to_hir(&program);
            let graph = build_name_graph(&hir);
            println!("{}", emit_schema_graph_json(&graph, source.path()));
            Ok(())
        }
        "schema-boundary" => {
            let program = parse_or_abort(&source)?;
            let hir = lower_program_to_hir(&program);
            let graph = build_name_graph(&hir);
            let plan = plan_schema_boundary(&graph);
            println!("{}", emit_schema_boundary_plan_json(&plan));
            Ok(())
        }
        "typed-ir" => {
            let program = parse_or_abort(&source)?;
            let checked = check_or_abort(&program)?;
            println!(
                "{}",
                emit_typed_ir_json(&lower_checked_program_to_typed_ir(&checked))
            );
            Ok(())
        }
        "render-ir" => {
            let program = parse_or_abort(&source)?;
            let checked = check_or_abort(&program)?;
            let typed = lower_checked_program_to_typed_ir(&checked);
            let render = lower_program_to_render_ir_with_typed_ir(&program, &typed)
                .map_err(|err| format!("Wex lowering failed: {}", err.message))?;
            println!("{}", emit_render_ir_json(&render));
            Ok(())
        }
        "wex-mir" | "patch-plan" => {
            let inspected = inspect_component_patch_plans(&source, component_name)?;
            match emit {
                "wex-mir" => println!("{}", emit_wex_mir_json(&inspected.mir)),
                "patch-plan" => println!("{}", emit_patch_plan_json(&inspected.patch)),
                _ => unreachable!(),
            }
            Ok(())
        }
        "runtime-adapter"
        | "browser-host-adapter"
        | "html-plan"
        | "css-plan"
        | "wasm-plan"
        | "bindings"
        | "report" => {
            let inspected = inspect_component_plans(&source, component_name)?;
            match emit {
                "runtime-adapter" => {
                    println!("{}", emit_runtime_adapter_json(&inspected.runtime_adapter))
                }
                "browser-host-adapter" => println!(
                    "{}",
                    emit_browser_host_adapter_js(&inspected.browser_host_adapter)
                ),
                "html-plan" => println!("{}", emit_html_plan_json(&inspected.html)),
                "css-plan" => println!("{}", emit_css_plan_json(&inspected.css)),
                "wasm-plan" => println!("{}", emit_wasm_plan_json(&inspected.wasm)),
                "bindings" => println!("{}", emit_bindings_json(&inspected.bindings)),
                "report" => println!("{}", emit_report_json(&inspected.report)),
                _ => unreachable!(),
            }
            Ok(())
        }
        _ => Err(usage.to_string()),
    }
}

// Quality-lint function: run_tree.
fn run_tree(args: &[String]) -> Result<(), String> {
    let usage = "Usage: wexc tree [--component <Name>] <path-to-file.wex>";
    let mut component_name = None;
    let mut source_path = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--component" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                component_name = Some(value.as_str());
                index += 2;
            }
            value if value.starts_with("--") => return Err(usage.to_string()),
            value => {
                if source_path.is_some() {
                    return Err(usage.to_string());
                }
                source_path = Some(Path::new(value).to_path_buf());
                index += 1;
            }
        }
    }

    let source_path = source_path.ok_or_else(|| usage.to_string())?;
    let program = load_program_with_imports(&source_path)?;
    let checked = check_or_abort(&program)?;
    let typed = lower_checked_program_to_typed_ir(&checked);
    let render = lower_program_to_render_ir_with_typed_ir(&program, &typed)
        .map_err(|err| format!("Wex lowering failed: {}", err.message))?;
    let components = select_tree_components(&render.components, component_name)?;
    println!("{}", emit_component_tree(&components));
    Ok(())
}

// Quality-lint function: select_tree_components.
fn select_tree_components<'a>(
    components: &'a [RenderComponent],
    selected: Option<&str>,
) -> Result<Vec<&'a RenderComponent>, String> {
    if let Some(name) = selected {
        let Some(component) = components.iter().find(|component| component.name == name) else {
            return Err(format!("Wex tree failed: component `{name}` not found."));
        };
        return Ok(vec![component]);
    }
    Ok(components.iter().collect())
}

// Quality-lint function: emit_component_tree.
fn emit_component_tree(components: &[&RenderComponent]) -> String {
    let mut out = String::new();
    for (index, component) in components.iter().enumerate() {
        if index > 0 {
            out.push('\n');
        }
        out.push_str("component ");
        out.push_str(&component.name);
        out.push('\n');
        emit_tree_node(&mut out, &component.root, 0);
    }
    out
}

// Quality-lint function: emit_tree_node.
fn emit_tree_node(out: &mut String, node: &RenderNode, depth: usize) {
    out.push_str(&"  ".repeat(depth));
    out.push_str("- ");
    out.push_str(&tree_node_label(node));
    out.push('\n');
    for child in &node.children {
        emit_tree_node(out, child, depth + 1);
    }
}

// Quality-lint function: tree_node_label.
fn tree_node_label(node: &RenderNode) -> String {
    match &node.kind {
        RenderNodeKind::Element { tag } => format!("{tag}{}", tree_attrs(node)),
        RenderNodeKind::Text => format!("text({})", tree_text(node)),
        RenderNodeKind::Fragment => "fragment".to_string(),
        RenderNodeKind::Conditional => "if".to_string(),
        RenderNodeKind::Repeated => tree_repeat_label(node),
        RenderNodeKind::Match => "match".to_string(),
    }
}

// Quality-lint function: tree_attrs.
fn tree_attrs(node: &RenderNode) -> String {
    let attrs = node
        .attrs
        .iter()
        .filter(|attr| attr.name != "class" && attr.name != "style")
        .map(|attr| format!(" {}={}", attr.name, tree_attr_value(&attr.value)))
        .collect::<String>();
    if attrs.is_empty() {
        return String::new();
    }
    attrs
}

// Quality-lint function: tree_attr_value.
fn tree_attr_value(value: &CheckedAttributeValue) -> String {
    match value {
        CheckedAttributeValue::ConstString(value) => format!("\"{}\"", value),
        CheckedAttributeValue::ConstInt(value) => value.to_string(),
        CheckedAttributeValue::ConstBool(value) => value.to_string(),
        CheckedAttributeValue::EventHandler => "handler".to_string(),
        CheckedAttributeValue::Expr { display, .. } => format!("{{{display}}}"),
    }
}

// Quality-lint function: tree_text.
fn tree_text(node: &RenderNode) -> String {
    match node.text.as_ref() {
        Some(CheckedAttributeValue::ConstString(value)) => format!("\"{}\"", value),
        Some(CheckedAttributeValue::ConstInt(value)) => value.to_string(),
        Some(CheckedAttributeValue::ConstBool(value)) => value.to_string(),
        Some(CheckedAttributeValue::Expr { display, .. }) => format!("{{{display}}}"),
        Some(CheckedAttributeValue::EventHandler) | None => String::new(),
    }
}

// Quality-lint function: tree_repeat_label.
fn tree_repeat_label(node: &RenderNode) -> String {
    let Some(source) = &node.repeat_source else {
        return "for".to_string();
    };
    format!(
        "for {} in {} key {}",
        source.item_binding, source.iterable, source.key_expr
    )
}

// Quality-lint function: parse_u64_flag.
fn parse_u64_flag(flag: &str, value: &str) -> Result<u64, String> {
    value
        .parse::<u64>()
        .map_err(|_| format!("Invalid {flag} value `{value}`. Expected an integer."))
}

// Quality-lint function: parse_u32_flag.
fn parse_u32_flag(flag: &str, value: &str) -> Result<u32, String> {
    value
        .parse::<u32>()
        .map_err(|_| format!("Invalid {flag} value `{value}`. Expected an integer."))
}

// Quality-lint function: parse_f64_flag.
fn parse_f64_flag(flag: &str, value: &str) -> Result<f64, String> {
    let number = value
        .parse::<f64>()
        .map_err(|_| format!("Invalid {flag} value `{value}`. Expected a number."))?;
    if !number.is_finite() {
        return Err(format!(
            "Invalid {flag} value `{value}`. Expected a finite number."
        ));
    }
    Ok(number)
}

// Quality-lint function: normalize_site_url.
fn normalize_site_url(value: &str) -> Result<String, String> {
    let site = value.trim().trim_end_matches('/');
    if site.is_empty() {
        return Err("Invalid --site value: expected an absolute site URL.".to_string());
    }
    if !is_absolute_http_url(site) {
        return Err(format!(
            "Invalid --site value `{value}`. Expected an absolute http(s) URL."
        ));
    }
    if site.contains('?') || site.contains('#') {
        return Err(format!(
            "Invalid --site value `{value}`. Site URL must not include query or fragment."
        ));
    }
    Ok(site.to_string())
}

// Quality-lint function: apply_site_canonical.
fn apply_site_canonical(html: &mut wex_compiler::HtmlPlan, site: Option<&str>) {
    let Some(site) = site else {
        return;
    };
    apply_route_canonical(html, site, &format!("/{}", html.component_name));
}

// Quality-lint function: apply_route_canonical.
fn apply_route_canonical(html: &mut wex_compiler::HtmlPlan, site: &str, route_path: &str) {
    let Some(seo) = html.seo.as_mut() else {
        return;
    };
    if seo.canonical.is_none() {
        seo.canonical = Some(canonical_from_site_route(site, route_path));
    }
}

// Quality-lint function: canonical_from_site_route.
fn canonical_from_site_route(site: &str, route_path: &str) -> String {
    if route_path == "/" {
        format!("{site}/")
    } else {
        format!("{site}{}", route_path)
    }
}

// Quality-lint function: validate_seo_url_policy.
fn validate_seo_url_policy(html: &wex_compiler::HtmlPlan) -> Result<(), String> {
    let Some(seo) = &html.seo else {
        return Ok(());
    };
    if let Some(canonical) = &seo.canonical {
        require_absolute_canonical_url("canonical", canonical)?;
    }
    if let Some(image) = &seo.image {
        require_absolute_canonical_url("social preview image", image)?;
    }
    Ok(())
}

// Quality-lint function: require_absolute_canonical_url.
fn require_absolute_canonical_url(label: &str, value: &str) -> Result<(), String> {
    if !is_absolute_http_url(value) {
        return Err(format!(
            "Wex build failed: SEO {label} URL `{value}` must be an absolute http(s) URL."
        ));
    }
    if value.contains('#') {
        return Err(format!(
            "Wex build failed: SEO {label} URL `{value}` must not include a fragment."
        ));
    }
    Ok(())
}

// Quality-lint function: is_absolute_http_url.
fn is_absolute_http_url(value: &str) -> bool {
    value.starts_with("https://") || value.starts_with("http://")
}

// Quality-lint function: run_debug_check.
fn run_debug_check(args: &[String]) -> Result<(), String> {
    let Some(path) = args.first() else {
        print_diagnostic(&Diagnostic::missing_input());
        return Err("Compilation aborted.".to_string());
    };

    if args.len() > 1 {
        print_diagnostic(&Diagnostic::too_many_arguments());
        return Err("Compilation aborted.".to_string());
    }

    let source = match fs::read_to_string(path) {
        Ok(text) => text,
        Err(err) => {
            print_diagnostic(&Diagnostic::file_not_found(path.clone(), err));
            return Err("Compilation aborted.".to_string());
        }
    };

    let source = SourceFile::new(path.clone(), source);
    let program = match parse_source(&source) {
        Ok(program) => program,
        Err(diagnostic) => {
            print_diagnostic(&diagnostic);
            return Err("Compilation aborted.".to_string());
        }
    };

    match check_program(&program) {
        Ok(checked_program) => {
            println!("{checked_program:#?}");
            Ok(())
        }
        Err(diagnostic) => {
            print_diagnostic(&diagnostic);
            Err("Compilation aborted.".to_string())
        }
    }
}

// Quality-lint function: run_build.
fn run_build(args: &[String]) -> Result<(), String> {
    let build_args = parse_build_args(args)?;
    let source_path = &build_args.source_path;
    let program = load_program_with_imports(source_path)?;
    let source_display = source_path.display().to_string();
    let mut artifacts = plan_build_artifacts(
        &program,
        build_args.component_name.as_deref(),
        &source_display,
        BuildOutputOverrides::default(),
        |html| {
            apply_site_canonical(html, build_args.site.as_deref());
            validate_seo_url_policy(html)
        },
    )
    .map_err(build_artifacts_error_to_cli)?;

    fs::create_dir_all(&build_args.out_dir).map_err(|err| {
        format!(
            "Cannot create output directory `{}`: {err}",
            build_args.out_dir.display()
        )
    })?;
    let wasm_build_dir = build_args.out_dir.join(".wex-wasm-build");
    finalize_and_write_build_artifacts(
        &mut artifacts,
        &build_args.out_dir,
        &wasm_build_dir,
        &BuildArtifactWriteTarget::AppBuild,
        build_args.profile,
        |report| validate_build_budgets(report, &build_args),
    )?;
    remove_wasm_build_dir(&wasm_build_dir)?;

    println!(
        "Built {} -> {}",
        artifacts.component_name,
        build_args
            .out_dir
            .canonicalize()
            .unwrap_or(build_args.out_dir)
            .display()
    );
    Ok(())
}

// Quality-lint function: remove_wasm_build_dir.
fn remove_wasm_build_dir(wasm_build_dir: &Path) -> Result<(), String> {
    if !wasm_build_dir.exists() {
        return Ok(());
    }
    if !wasm_build_dir.is_dir() {
        return Err(format!(
            "Cannot remove Wasm build directory `{}` because it is not a directory.",
            wasm_build_dir.display()
        ));
    }
    fs::remove_dir_all(wasm_build_dir).map_err(|err| {
        format!(
            "Cannot remove Wasm build directory `{}`: {err}",
            wasm_build_dir.display()
        )
    })
}

// Quality-lint function: validate_build_budgets.
fn validate_build_budgets(
    report: &wex_compiler::ReportPlan,
    build_args: &BuildArgs,
) -> Result<(), String> {
    if let Some(max_initial_bytes) = build_args.max_initial_bytes {
        validate_initial_transfer_budget(report, max_initial_bytes).map_err(|err| err.message)?;
    }
    if let Some(max_critical_css_bytes) = build_args.max_critical_css_bytes {
        validate_critical_css_budget(report, max_critical_css_bytes).map_err(|err| err.message)?;
    }
    if let Some(max_wasm_bytes) = build_args.max_wasm_bytes {
        validate_wasm_size_budget(report, max_wasm_bytes).map_err(|err| err.message)?;
    }
    if let Some(max_host_boundary_calls) = build_args.max_host_boundary_calls {
        validate_host_boundary_call_budget(report, max_host_boundary_calls)
            .map_err(|err| err.message)?;
    }
    Ok(())
}

// Quality-lint function: build_artifacts_error_to_cli.
fn build_artifacts_error_to_cli(err: BuildArtifactsError) -> String {
    match err {
        BuildArtifactsError::Diagnostic(diagnostic) => {
            print_diagnostic(&diagnostic);
            "Compilation aborted.".to_string()
        }
        BuildArtifactsError::Message(message) => message,
    }
}

#[derive(Debug, Clone)]
// Quality-lint struct: InspectedComponentPlans.
struct InspectedComponentPlans {
    html: wex_compiler::HtmlPlan,
    css: wex_compiler::CssPlan,
    wasm: wex_compiler::WasmPlan,
    bindings: wex_compiler::BindingPlan,
    runtime_adapter: wex_compiler::RuntimeAdapterPlan,
    browser_host_adapter: wex_compiler::BrowserHostAdapterPlan,
    report: wex_compiler::ReportPlan,
}

// Quality-lint struct: InspectedPatchPlans.
struct InspectedPatchPlans {
    mir: wex_compiler::WexMirComponent,
    patch: wex_compiler::PatchPlan,
}

// Quality-lint function: inspect_component_patch_plans.
fn inspect_component_patch_plans(
    source: &SourceFile,
    component_name: Option<&str>,
) -> Result<InspectedPatchPlans, String> {
    let program = parse_or_abort(source)?;
    let checked = check_or_abort(&program)?;
    let typed = lower_checked_program_to_typed_ir(&checked);
    let render = lower_program_to_render_ir_with_typed_ir(&program, &typed)
        .map_err(|err| format!("Wex lowering failed: {}", err.message))?;
    let component = select_component(&render, component_name)?;
    let mir = plan_wex_mir(component)
        .map_err(|err| format!("WexMIR planning failed: {}", err.message))?;
    let patch = plan_patch_from_wex_mir(&mir);

    Ok(InspectedPatchPlans { mir, patch })
}

// Quality-lint function: inspect_component_plans.
fn inspect_component_plans(
    source: &SourceFile,
    component_name: Option<&str>,
) -> Result<InspectedComponentPlans, String> {
    let program = parse_or_abort(source)?;
    let checked = check_or_abort(&program)?;
    let typed = lower_checked_program_to_typed_ir(&checked);
    let render = lower_program_to_render_ir_with_typed_ir(&program, &typed)
        .map_err(|err| format!("Wex lowering failed: {}", err.message))?;
    let component = select_component(&render, component_name)?;
    let html =
        plan_html(component).map_err(|err| format!("HTML planning failed: {}", err.message))?;
    let css = plan_css(component).map_err(|err| format!("CSS planning failed: {}", err.message))?;
    let mir = plan_wex_mir(component)
        .map_err(|err| format!("WexMIR planning failed: {}", err.message))?;
    let patch = plan_patch_from_wex_mir(&mir);
    let wasm = if mir.handlers.is_empty() {
        plan_static_wasm_from_wex_mir(&mir)
    } else {
        plan_wasm(component).map_err(format_wasm_error)?
    };
    let wasm_loading = if wasm.handlers.is_empty() {
        plan_static_wasm_loading_manifest(&wasm.component_name)
    } else {
        plan_wasm_loading_manifest(&wasm)
    };
    let bindings = plan_bindings(component, &wasm)
        .map_err(|err| format!("Binding planning failed: {}", err.message))?;
    let runtime_adapter = plan_runtime_adapter(&bindings, &patch, &wasm_loading);
    let browser_host_adapter = plan_browser_host_adapter_with_patch(&runtime_adapter, &patch);
    let tailwind = plan_tailwind(component)
        .map_err(|err| format!("Tailwind planning failed: {}", err.message))?;
    let interactivity = split_interactivity(component);
    let report = plan_report(ReportInputs {
        component,
        html: &html,
        css: &css,
        wasm: &wasm,
        bindings: &bindings,
        tailwind: &tailwind,
        interactivity: &interactivity,
        patch_plan: &patch,
        wasm_loading: &wasm_loading,
        source: source.path(),
    })
    .map_err(|err| format!("Report planning failed: {}", err.message))?;

    Ok(InspectedComponentPlans {
        html,
        css,
        wasm,
        bindings,
        runtime_adapter,
        browser_host_adapter,
        report,
    })
}

// Quality-lint function: parse_or_abort.
fn parse_or_abort(source: &SourceFile) -> Result<Program, String> {
    parse_source(source).map_err(|diagnostic| {
        print_diagnostic(&diagnostic);
        "Compilation aborted.".to_string()
    })
}

// Quality-lint function: check_or_abort.
fn check_or_abort(program: &Program) -> Result<wex_compiler::CheckedProgram, String> {
    check_program(program).map_err(|diagnostic| {
        print_diagnostic(&diagnostic);
        "Compilation aborted.".to_string()
    })
}

// Quality-lint struct: BuildArgs.
struct BuildArgs {
    out_dir: PathBuf,
    source_path: PathBuf,
    component_name: Option<String>,
    site: Option<String>,
    profile: BuildProfile,
    max_initial_bytes: Option<u64>,
    max_critical_css_bytes: Option<u64>,
    max_wasm_bytes: Option<u64>,
    max_host_boundary_calls: Option<u32>,
}

// Quality-lint function: parse_build_args.
fn parse_build_args(args: &[String]) -> Result<BuildArgs, String> {
    let usage = "Usage: wexc build --out <dir> [--profile <dev|production>] [--component <Name>] [--site <absolute-url>] [--max-initial-bytes <N>] [--max-critical-css-bytes <N>] [--max-wasm-bytes <N>] [--max-host-boundary-calls <N>] <path-to-file.wex>";
    let mut out_dir = None;
    let mut component_name = None;
    let mut site = None;
    let mut profile = BuildProfile::Dev;
    let mut max_initial_bytes = None;
    let mut max_critical_css_bytes = None;
    let mut max_wasm_bytes = None;
    let mut max_host_boundary_calls = None;
    let mut source_path = None;
    let mut index = 0;

    while index < args.len() {
        match args[index].as_str() {
            "--out" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                out_dir = Some(Path::new(value).to_path_buf());
                index += 2;
            }
            "--component" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                component_name = Some(value.clone());
                index += 2;
            }
            "--profile" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                profile = parse_build_profile(value)?;
                index += 2;
            }
            "--site" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                site = Some(normalize_site_url(value)?);
                index += 2;
            }
            "--max-initial-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                max_initial_bytes = Some(parse_u64_flag("--max-initial-bytes", value)?);
                index += 2;
            }
            "--max-critical-css-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                max_critical_css_bytes = Some(parse_u64_flag("--max-critical-css-bytes", value)?);
                index += 2;
            }
            "--max-wasm-bytes" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                max_wasm_bytes = Some(parse_u64_flag("--max-wasm-bytes", value)?);
                index += 2;
            }
            "--max-host-boundary-calls" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                max_host_boundary_calls = Some(parse_u32_flag("--max-host-boundary-calls", value)?);
                index += 2;
            }
            value if value.starts_with("--") => return Err(usage.to_string()),
            value => {
                if source_path.is_some() {
                    return Err(usage.to_string());
                }
                source_path = Some(Path::new(value).to_path_buf());
                index += 1;
            }
        }
    }

    Ok(BuildArgs {
        out_dir: out_dir.ok_or_else(|| usage.to_string())?,
        component_name,
        site,
        profile,
        max_initial_bytes,
        max_critical_css_bytes,
        max_wasm_bytes,
        max_host_boundary_calls,
        source_path: source_path.ok_or_else(|| usage.to_string())?,
    })
}

// Quality-lint function: parse_build_profile.
/// Parses the CLI build profile flag used by build commands.
pub(crate) fn parse_build_profile(value: &str) -> Result<BuildProfile, String> {
    match value {
        "dev" => Ok(BuildProfile::Dev),
        "production" | "prod" => Ok(BuildProfile::Production),
        _ => Err(format!(
            "Invalid --profile value `{value}`. Expected `dev` or `production`."
        )),
    }
}

// Quality-lint function: load_program_with_imports.
fn load_program_with_imports(entry_path: &Path) -> Result<Program, String> {
    let mut seen = HashSet::new();
    load_program_recursive(entry_path, true, &mut seen)
}

// Quality-lint function: load_program_recursive.
fn load_program_recursive(
    path: &Path,
    keep_entry_items_first: bool,
    seen: &mut HashSet<PathBuf>,
) -> Result<Program, String> {
    let canonical = path.canonicalize().map_err(|err| {
        print_diagnostic(&Diagnostic::file_not_found(path.display().to_string(), err));
        "Compilation aborted.".to_string()
    })?;

    if !seen.insert(canonical.clone()) {
        return Ok(empty_program());
    }

    let source_text = fs::read_to_string(&canonical).map_err(|err| {
        print_diagnostic(&Diagnostic::file_not_found(
            canonical.display().to_string(),
            err,
        ));
        "Compilation aborted.".to_string()
    })?;
    let source = SourceFile::new(canonical.display().to_string(), source_text);
    let program = parse_source(&source).map_err(|diagnostic| {
        print_diagnostic(&diagnostic);
        "Compilation aborted.".to_string()
    })?;

    let mut own_items = program
        .items
        .iter()
        .filter(|item| !matches!(item, Item::Import(_)))
        .cloned()
        .collect::<Vec<_>>();
    let mut imported_items = Vec::new();
    for item in &program.items {
        if let Item::Import(import) = item {
            if import.is_icons || import.path == "lucide" {
                continue;
            }
            let import_path = canonical
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(&import.path);
            let imported = load_program_recursive(&import_path, false, seen)?;
            imported_items.extend(imported.items);
        }
    }

    let mut items = if keep_entry_items_first {
        own_items.extend(imported_items);
        own_items
    } else {
        imported_items.extend(own_items);
        imported_items
    };
    if keep_entry_items_first {
        attach_imported_styles_to_page(&mut items);
    }

    Ok(Program {
        items,
        span: program.span,
    })
}

// Quality-lint function: attach_imported_styles_to_page.
fn attach_imported_styles_to_page(items: &mut Vec<Item>) {
    let mut style_items = Vec::new();
    items.retain(|item| {
        if let Item::Style(style) = item {
            style_items.extend(style.items.clone());
            false
        } else {
            true
        }
    });
    if style_items.is_empty() {
        return;
    }
    if let Some(Item::Page(page)) = items.iter_mut().find(|item| matches!(item, Item::Page(_))) {
        if let Some(style_scoped) = &mut page.body.style_scoped {
            style_scoped.items.extend(style_items);
        } else {
            page.body.style_scoped = Some(wex_compiler::StyleSheet {
                items: style_items,
                span: page.span,
            });
        }
    }
}

// Quality-lint function: empty_program.
fn empty_program() -> Program {
    Program {
        items: Vec::new(),
        span: SourceSpan::new(wex_compiler::SourceId(0), 0, 0),
    }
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

// Quality-lint function: format_wasm_error.
fn format_wasm_error(err: wex_compiler::WasmBuildError) -> String {
    match err {
        wex_compiler::WasmBuildError::NoHandlers { component_name } => {
            format!("Wasm planning failed: component `{component_name}` has no handlers.")
        }
        wex_compiler::WasmBuildError::MirInvalid { message } => {
            format!("Wasm planning failed: {message}")
        }
        wex_compiler::WasmBuildError::Io { message } => {
            format!("Wasm build I/O failed: {message}")
        }
        wex_compiler::WasmBuildError::BuildFailed { status, stderr } => {
            format!("Wasm build failed with status {status:?}: {stderr}")
        }
    }
}

// Quality-lint function: print_diagnostic.
fn print_diagnostic(diagnostic: &Diagnostic) {
    eprintln!("{}", diagnostic.to_cli_string());
}

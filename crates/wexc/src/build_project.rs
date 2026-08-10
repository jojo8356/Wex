use std::{
    collections::HashMap,
    fs,
    path::{Component, Path, PathBuf},
};

use serde_json::Value;

use super::{
    apply_route_canonical,
    atomic_publish::{cleanup_staging_dir, create_sibling_staging_dir, publish_staged_directory},
    build_artifacts_error_to_cli, escape_json_string, finalize_and_write_build_artifacts,
    load_program_with_imports, normalize_site_url, parse_build_profile, plan_build_artifacts,
    project_outputs::{
        project_route_outputs, reject_duplicate_project_route_outputs, ProjectRouteOutputs,
    },
    validate_seo_url_policy, BuildArtifactWriteTarget, BuildOutputOverrides, BuildProfile,
};

// Quality-lint struct: ProjectConfig.
struct ProjectConfig {
    site: String,
    routing: ProjectRoutingConfig,
    routes: Vec<ProjectRouteConfig>,
}

#[derive(Debug, Clone)]
// Quality-lint struct: ProjectRoutingConfig.
struct ProjectRoutingConfig {
    mode: ProjectRoutingMode,
    convention: String,
    routes_dir: Option<PathBuf>,
    route_extensions: Vec<String>,
    index_names: Vec<String>,
    leaf_names: Vec<String>,
}

#[derive(Debug, Clone, Copy, Eq, PartialEq)]
// Quality-lint enum: ProjectRoutingMode.
enum ProjectRoutingMode {
    Manual,
    FileSystem,
}

#[derive(Debug, Clone)]
// Quality-lint struct: ProjectRouteConfig.
struct ProjectRouteConfig {
    path: String,
    source: PathBuf,
    component: Option<String>,
    outputs: ProjectRouteOutputs,
}

#[derive(Debug, Clone)]
// Quality-lint struct: BuiltProjectRoute.
struct BuiltProjectRoute {
    path: String,
    component: String,
    html_output: String,
    report_output: String,
    canonical: Option<String>,
}

// Quality-lint function: run_build_project.
pub(super) fn run_build_project(args: &[String]) -> Result<(), String> {
    let project_args = parse_build_project_args(args)?;
    let config = parse_project_config(&project_args.config_path)?;

    let staging_dir = create_sibling_staging_dir(&project_args.out_dir, ".wex-project-staging")?;
    let result = (|| {
        let mut built_routes = Vec::new();
        for route in &config.routes {
            built_routes.push(build_project_route(
                &staging_dir,
                &config,
                route,
                project_args.profile,
            )?);
        }
        reject_duplicate_canonical_routes(&built_routes)?;
        remove_project_wasm_build_dir(&staging_dir)?;

        fs::write(
            staging_dir.join("sitemap-index.xml"),
            emit_project_sitemap_xml(&built_routes),
        )
        .map_err(|err| format!("Cannot write project sitemap output: {err}"))?;
        fs::write(
            staging_dir.join("project-report.json"),
            emit_project_report_json(&config, &built_routes),
        )
        .map_err(|err| format!("Cannot write project report output: {err}"))?;

        publish_staged_directory(
            &staging_dir,
            &project_args.out_dir,
            ".wex-project-backup",
            "project",
        )
    })();

    match result {
        Ok(()) => {}
        Err(err) => {
            cleanup_staging_dir(&staging_dir);
            return Err(err);
        }
    }

    println!(
        "Built Wex project -> {}",
        project_args
            .out_dir
            .canonicalize()
            .unwrap_or(project_args.out_dir)
            .display()
    );
    Ok(())
}

// Quality-lint function: reject_duplicate_canonical_routes.
fn reject_duplicate_canonical_routes(routes: &[BuiltProjectRoute]) -> Result<(), String> {
    let mut canonical_owners: HashMap<String, String> = HashMap::new();
    for route in routes {
        if let Some(canonical) = &route.canonical {
            if let Some(existing) = canonical_owners.insert(canonical.clone(), route.path.clone()) {
                return Err(format!(
                    "Wex project build failed: duplicate canonical `{canonical}` for routes `{existing}` and `{}`.",
                    route.path
                ));
            }
        }
    }
    Ok(())
}

// Quality-lint function: build_project_route.
fn build_project_route(
    out_dir: &Path,
    config: &ProjectConfig,
    route: &ProjectRouteConfig,
    profile: BuildProfile,
) -> Result<BuiltProjectRoute, String> {
    let program = load_program_with_imports(&route.source)?;
    let route_source_display = route.source.display().to_string();
    let mut artifacts = plan_build_artifacts(
        &program,
        route.component.as_deref(),
        &route_source_display,
        build_output_overrides_for_route(&route.outputs),
        |html| {
            apply_route_canonical(html, &config.site, &route.path);
            validate_seo_url_policy(html)
        },
    )
    .map_err(build_artifacts_error_to_cli)?;

    let wasm_build_dir = out_dir
        .join(".wex-wasm-build")
        .join(&route.outputs.wasm_build_subdir);

    finalize_and_write_build_artifacts(
        &mut artifacts,
        out_dir,
        &wasm_build_dir,
        &BuildArtifactWriteTarget::ProjectRoute {
            report_output: route.outputs.report.clone(),
        },
        profile,
        |_| Ok(()),
    )?;
    Ok(BuiltProjectRoute {
        path: route.path.clone(),
        component: artifacts.component_name,
        html_output: artifacts.report.outputs.html,
        report_output: route.outputs.report.clone(),
        canonical: artifacts.html.seo.and_then(|seo| seo.canonical),
    })
}

// Quality-lint function: build_output_overrides_for_route.
fn build_output_overrides_for_route(outputs: &ProjectRouteOutputs) -> BuildOutputOverrides {
    outputs.route_artifact_entries().fold(
        BuildOutputOverrides::default(),
        |overrides, (artifact, output)| overrides.with_output(artifact, output.to_string()),
    )
}

// Quality-lint function: remove_project_wasm_build_dir.
fn remove_project_wasm_build_dir(staging_dir: &Path) -> Result<(), String> {
    let wasm_build_dir = staging_dir.join(".wex-wasm-build");
    if !wasm_build_dir.exists() {
        return Ok(());
    }
    fs::remove_dir_all(&wasm_build_dir).map_err(|err| {
        format!(
            "Cannot remove project Wasm build directory `{}` before publishing: {err}",
            wasm_build_dir.display()
        )
    })
}

// Quality-lint function: emit_project_sitemap_xml.
fn emit_project_sitemap_xml(routes: &[BuiltProjectRoute]) -> String {
    let mut xml = String::new();
    xml.push_str(r#"<?xml version="1.0" encoding="UTF-8"?>"#);
    xml.push_str(r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#);
    for route in routes {
        if let Some(canonical) = &route.canonical {
            xml.push_str("<url><loc>");
            xml.push_str(&escape_xml_text(canonical));
            xml.push_str("</loc></url>");
        }
    }
    xml.push_str("</urlset>");
    xml
}

// Quality-lint function: emit_project_report_json.
fn emit_project_report_json(config: &ProjectConfig, routes: &[BuiltProjectRoute]) -> String {
    let mut json = String::new();
    json.push_str(r#"{"schema_version":"wex.project-report.v1","#);
    json.push_str(r#""site":""#);
    json.push_str(&escape_json_string(&config.site));
    json.push_str(r#"","routing":{"mode":""#);
    json.push_str(match config.routing.mode {
        ProjectRoutingMode::Manual => "manual",
        ProjectRoutingMode::FileSystem => "file-system",
    });
    json.push_str(r#"","convention":""#);
    json.push_str(&escape_json_string(&config.routing.convention));
    json.push_str(r#""},"sitemap":"sitemap-index.xml","routes":["#);
    for (index, route) in routes.iter().enumerate() {
        if index > 0 {
            json.push(',');
        }
        json.push('{');
        json.push_str(r#""path":""#);
        json.push_str(&escape_json_string(&route.path));
        json.push_str(r#"","component":""#);
        json.push_str(&escape_json_string(&route.component));
        json.push_str(r#"","html":""#);
        json.push_str(&escape_json_string(&route.html_output));
        json.push_str(r#"","report":""#);
        json.push_str(&escape_json_string(&route.report_output));
        json.push_str(r#"","canonical":"#);
        match &route.canonical {
            Some(canonical) => {
                json.push('"');
                json.push_str(&escape_json_string(canonical));
                json.push('"');
            }
            None => json.push_str("null"),
        }
        json.push('}');
    }
    json.push_str("]}");
    json
}

// Quality-lint function: escape_xml_text.
fn escape_xml_text(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}

// Quality-lint struct: BuildProjectArgs.
struct BuildProjectArgs {
    out_dir: PathBuf,
    config_path: PathBuf,
    profile: BuildProfile,
}

// Quality-lint function: parse_build_project_args.
fn parse_build_project_args(args: &[String]) -> Result<BuildProjectArgs, String> {
    let usage =
        "Usage: wexc build-project --config <wex-project.json> --out <dir> [--profile <dev|production>]";
    let mut out_dir = None;
    let mut config_path = None;
    let mut profile = BuildProfile::Dev;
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
            "--config" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                config_path = Some(Path::new(value).to_path_buf());
                index += 2;
            }
            "--profile" => {
                let Some(value) = args.get(index + 1) else {
                    return Err(usage.to_string());
                };
                profile = parse_build_profile(value)?;
                index += 2;
            }
            _ => return Err(usage.to_string()),
        }
    }
    Ok(BuildProjectArgs {
        out_dir: out_dir.ok_or_else(|| usage.to_string())?,
        config_path: config_path.ok_or_else(|| usage.to_string())?,
        profile,
    })
}

// Quality-lint function: parse_project_config.
fn parse_project_config(path: &Path) -> Result<ProjectConfig, String> {
    let text = fs::read_to_string(path)
        .map_err(|err| format!("Cannot read project config `{}`: {err}", path.display()))?;
    let value: Value = serde_json::from_str(&text)
        .map_err(|err| format!("Cannot parse project config `{}`: {err}", path.display()))?;
    let object = value
        .as_object()
        .ok_or_else(|| "Wex project config must be a JSON object.".to_string())?;
    let site = object
        .get("site")
        .and_then(Value::as_str)
        .ok_or_else(|| "Wex project config field `site` is required.".to_string())
        .and_then(normalize_site_url)?;
    let base_dir = path.parent().unwrap_or_else(|| Path::new("."));
    let routing = parse_project_routing_config(base_dir, object)?;
    let routes_value = object.get("routes").and_then(Value::as_array);

    if object.get("routes").is_some() && routes_value.is_none() {
        return Err("Wex project config field `routes` must be an array.".to_string());
    }

    let mut routes = Vec::new();
    if routing.mode == ProjectRoutingMode::FileSystem {
        routes.extend(discover_file_system_routes(&routing)?);
    }
    if let Some(explicit_routes) = routes_value {
        if explicit_routes.is_empty() && routing.mode == ProjectRoutingMode::Manual {
            return Err("Wex project config must declare at least one route.".to_string());
        }
        routes.extend(
            explicit_routes
                .iter()
                .enumerate()
                .map(|(index, route)| parse_project_route_config(base_dir, index, route))
                .collect::<Result<Vec<_>, _>>()?,
        );
    }
    if routes.is_empty() {
        return Err("Wex project config must declare at least one route.".to_string());
    }
    reject_duplicate_project_route_paths(&routes)?;
    reject_duplicate_project_route_outputs(
        routes
            .iter()
            .map(|route| (route.path.as_str(), &route.outputs)),
    )?;
    Ok(ProjectConfig {
        site,
        routing,
        routes,
    })
}

// Quality-lint function: parse_project_routing_config.
fn parse_project_routing_config(
    base_dir: &Path,
    object: &serde_json::Map<String, Value>,
) -> Result<ProjectRoutingConfig, String> {
    let Some(value) = object.get("routing") else {
        return Ok(ProjectRoutingConfig {
            mode: ProjectRoutingMode::Manual,
            convention: "manual".to_string(),
            routes_dir: None,
            route_extensions: vec!["wex".to_string()],
            index_names: vec!["index".to_string(), "_index".to_string()],
            leaf_names: Vec::new(),
        });
    };
    let routing = value
        .as_object()
        .ok_or_else(|| "Wex project config field `routing` must be a JSON object.".to_string())?;
    let mode = match routing.get("mode").and_then(Value::as_str).unwrap_or("manual") {
        "manual" => ProjectRoutingMode::Manual,
        "file-system" => ProjectRoutingMode::FileSystem,
        other => {
            return Err(format!(
                "Wex project routing mode `{other}` is not supported. Expected `manual` or `file-system`."
            ))
        }
    };
    let convention = routing
        .get("convention")
        .and_then(Value::as_str)
        .unwrap_or(match mode {
            ProjectRoutingMode::Manual => "manual",
            ProjectRoutingMode::FileSystem => "wex",
        })
        .to_string();
    match convention.as_str() {
        "manual" | "wex" | "next" | "solidstart" | "react-router" => {}
        other => {
            return Err(format!(
                "Wex project routing convention `{other}` is not supported."
            ))
        }
    }
    let routes_dir = routing
        .get("routesDir")
        .or_else(|| routing.get("routes_dir"))
        .and_then(Value::as_str)
        .map(|dir| base_dir.join(dir));
    if mode == ProjectRoutingMode::FileSystem && routes_dir.is_none() {
        return Err("Wex project routing mode `file-system` requires `routesDir`.".to_string());
    }
    let route_extensions =
        parse_string_array_field(routing, "routeExtensions", "route_extensions", &["wex"])?;
    let index_names =
        parse_string_array_field(routing, "indexNames", "index_names", &["index", "_index"])?;
    let default_leaf_names = match convention.as_str() {
        "next" => &["page"][..],
        _ => &[][..],
    };
    let leaf_names =
        parse_string_array_field(routing, "leafNames", "leaf_names", default_leaf_names)?;
    Ok(ProjectRoutingConfig {
        mode,
        convention,
        routes_dir,
        route_extensions,
        index_names,
        leaf_names,
    })
}

// Quality-lint function: parse_string_array_field.
fn parse_string_array_field(
    object: &serde_json::Map<String, Value>,
    camel_key: &str,
    snake_key: &str,
    defaults: &[&str],
) -> Result<Vec<String>, String> {
    let Some(value) = object.get(camel_key).or_else(|| object.get(snake_key)) else {
        return Ok(defaults.iter().map(|value| value.to_string()).collect());
    };
    let array = value
        .as_array()
        .ok_or_else(|| format!("Wex project routing field `{camel_key}` must be an array."))?;
    if array.is_empty() {
        return Err(format!(
            "Wex project routing field `{camel_key}` must not be empty."
        ));
    }
    array
        .iter()
        .map(|item| {
            item.as_str()
                .filter(|text| !text.trim().is_empty())
                .map(|text| text.trim().trim_start_matches('.').to_string())
                .ok_or_else(|| {
                    format!("Wex project routing field `{camel_key}` must contain only strings.")
                })
        })
        .collect()
}

// Quality-lint function: discover_file_system_routes.
fn discover_file_system_routes(
    routing: &ProjectRoutingConfig,
) -> Result<Vec<ProjectRouteConfig>, String> {
    let routes_dir = routing
        .routes_dir
        .as_ref()
        .ok_or_else(|| "Wex file-system routing requires routesDir.".to_string())?;
    if !routes_dir.is_dir() {
        return Err(format!(
            "Wex file-system routing directory `{}` does not exist.",
            routes_dir.display()
        ));
    }

    let mut files = Vec::new();
    collect_route_files(routes_dir, routes_dir, routing, &mut files)?;
    files.sort();
    files
        .into_iter()
        .map(|source| {
            let path = route_path_from_file(routes_dir, &source, routing)?;
            let outputs = project_route_outputs(&path)?;
            Ok(ProjectRouteConfig {
                path,
                source,
                component: None,
                outputs,
            })
        })
        .collect()
}

// Quality-lint function: collect_route_files.
fn collect_route_files(
    root: &Path,
    dir: &Path,
    routing: &ProjectRoutingConfig,
    files: &mut Vec<PathBuf>,
) -> Result<(), String> {
    for entry in fs::read_dir(dir)
        .map_err(|err| format!("Cannot read route directory `{}`: {err}", dir.display()))?
    {
        let entry = entry.map_err(|err| format!("Cannot read route entry: {err}"))?;
        let path = entry.path();
        let file_name = entry.file_name();
        let file_name = file_name.to_string_lossy();
        if file_name.starts_with('.') {
            continue;
        }
        if path.is_dir() {
            collect_route_files(root, &path, routing, files)?;
        } else if route_file_extension_matches(&path, routing) {
            let relative = path.strip_prefix(root).unwrap_or(&path);
            if relative
                .components()
                .any(|component| matches!(component, Component::ParentDir))
            {
                return Err(format!(
                    "Invalid route source `{}`: parent traversal is not allowed.",
                    path.display()
                ));
            }
            files.push(path);
        }
    }
    Ok(())
}

// Quality-lint function: route_file_extension_matches.
fn route_file_extension_matches(path: &Path, routing: &ProjectRoutingConfig) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .is_some_and(|ext| {
            routing
                .route_extensions
                .iter()
                .any(|allowed| allowed == ext)
        })
}

// Quality-lint function: route_path_from_file.
fn route_path_from_file(
    root: &Path,
    source: &Path,
    routing: &ProjectRoutingConfig,
) -> Result<String, String> {
    let relative = source
        .strip_prefix(root)
        .map_err(|_| format!("Route source `{}` is outside routesDir.", source.display()))?;
    let mut segments = Vec::new();
    let component_count = relative.components().count();
    for (index, component) in relative.components().enumerate() {
        let Component::Normal(name) = component else {
            return Err(format!(
                "Invalid route source `{}`: unsupported path component.",
                source.display()
            ));
        };
        let mut segment = name.to_string_lossy().to_string();
        let is_last = index + 1 == component_count;
        if is_last {
            segment = Path::new(&segment)
                .file_stem()
                .and_then(|stem| stem.to_str())
                .ok_or_else(|| format!("Invalid route source `{}`.", source.display()))?
                .to_string();
        }
        if routing
            .index_names
            .iter()
            .any(|index_name| index_name == &segment)
        {
            if !is_last {
                return Err(format!(
                    "Invalid route directory `{segment}` in `{}`: index names are only valid for files.",
                    source.display()
                ));
            }
            continue;
        }
        if routing
            .leaf_names
            .iter()
            .any(|leaf_name| leaf_name == &segment)
        {
            if !is_last {
                return Err(format!(
                    "Invalid route directory `{segment}` in `{}`: leaf names are only valid for files.",
                    source.display()
                ));
            }
            continue;
        }
        if segment.starts_with('(') && segment.ends_with(')') {
            continue;
        }
        for part in segment.split('.') {
            if part.is_empty() {
                return Err(format!(
                    "Invalid route segment `{segment}` in `{}`.",
                    source.display()
                ));
            }
            if part.starts_with('[')
                || part.starts_with('$')
                || part.contains("[...")
                || part.contains("[[")
            {
                return Err(format!(
                    "Dynamic file route segment `{part}` in `{}` requires prerender params before Wex can emit static SEO pages.",
                    source.display()
                ));
            }
            segments.push(part.to_string());
        }
    }
    let path = if segments.is_empty() {
        "/".to_string()
    } else {
        format!("/{}", segments.join("/"))
    };
    normalize_route_path(&path)
}

// Quality-lint function: reject_duplicate_project_route_paths.
fn reject_duplicate_project_route_paths(routes: &[ProjectRouteConfig]) -> Result<(), String> {
    let mut owners: HashMap<String, String> = HashMap::new();
    for route in routes {
        if let Some(existing) =
            owners.insert(route.path.clone(), route.source.display().to_string())
        {
            return Err(format!(
                "Wex project config has duplicate route path `{}` for sources `{existing}` and `{}`.",
                route.path,
                route.source.display()
            ));
        }
    }
    Ok(())
}

// Quality-lint function: parse_project_route_config.
fn parse_project_route_config(
    base_dir: &Path,
    index: usize,
    value: &Value,
) -> Result<ProjectRouteConfig, String> {
    let object = value
        .as_object()
        .ok_or_else(|| format!("Wex project route #{index} must be a JSON object."))?;
    let path = object
        .get("path")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("Wex project route #{index} field `path` is required."))?;
    let path = normalize_route_path(path)?;
    let source = object
        .get("source")
        .and_then(Value::as_str)
        .ok_or_else(|| format!("Wex project route `{path}` field `source` is required."))?;
    let component = object
        .get("component")
        .and_then(Value::as_str)
        .map(str::to_string);
    let outputs = project_route_outputs(&path)?;
    Ok(ProjectRouteConfig {
        path,
        source: base_dir.join(source),
        component,
        outputs,
    })
}

// Quality-lint function: normalize_route_path.
fn normalize_route_path(path: &str) -> Result<String, String> {
    let path = path.trim();
    if path.is_empty() || !path.starts_with('/') {
        return Err(format!(
            "Invalid route path `{path}`. Expected an absolute path starting with `/`."
        ));
    }
    if path.contains('?') || path.contains('#') || path.contains("..") {
        return Err(format!(
            "Invalid route path `{path}`. Query, fragment and parent traversal are not allowed."
        ));
    }
    if path.split('/').any(|segment| segment == ".") {
        return Err(format!(
            "Invalid route path `{path}`. Current-directory segments are not allowed."
        ));
    }
    if path == "/" {
        Ok("/".to_string())
    } else {
        Ok(path.trim_end_matches('/').to_string())
    }
}

#[cfg(test)]
mod tests {
    use std::{
        fs,
        path::PathBuf,
        process,
        time::{SystemTime, UNIX_EPOCH},
    };

    use super::remove_project_wasm_build_dir;

    #[test]
    // Quality-lint function: remove_project_wasm_build_dir_accepts_missing_temp_dir.
    fn remove_project_wasm_build_dir_accepts_missing_temp_dir() {
        let staging = test_temp_dir("missing-wasm-build-dir");
        remove_project_wasm_build_dir(&staging).expect("missing wasm build dir is ok");
        fs::remove_dir_all(staging).expect("cleanup staging");
    }

    #[test]
    // Quality-lint function: remove_project_wasm_build_dir_removes_existing_temp_dir.
    fn remove_project_wasm_build_dir_removes_existing_temp_dir() {
        let staging = test_temp_dir("existing-wasm-build-dir");
        let wasm_build = staging.join(".wex-wasm-build");
        fs::create_dir_all(wasm_build.join("route")).expect("create wasm build dir");

        remove_project_wasm_build_dir(&staging).expect("remove wasm build dir");

        assert!(!wasm_build.exists());
        fs::remove_dir_all(staging).expect("cleanup staging");
    }

    #[test]
    // Quality-lint function: remove_project_wasm_build_dir_rejects_present_non_directory.
    fn remove_project_wasm_build_dir_rejects_present_non_directory() {
        let staging = test_temp_dir("invalid-wasm-build-dir");
        let wasm_build = staging.join(".wex-wasm-build");
        fs::write(&wasm_build, "not a directory").expect("create invalid wasm build path");

        let err = remove_project_wasm_build_dir(&staging).expect_err("file should not be removed");

        assert!(err.contains("Cannot remove project Wasm build directory"));
        assert!(wasm_build.is_file());
        fs::remove_dir_all(staging).expect("cleanup staging");
    }

    // Quality-lint function: test_temp_dir.
    fn test_temp_dir(name: &str) -> PathBuf {
        let suffix = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let path = std::env::temp_dir().join(format!("wexc-{name}-{}-{suffix}", process::id()));
        fs::create_dir_all(&path).expect("create test temp dir");
        path
    }
}

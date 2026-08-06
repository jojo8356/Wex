use std::collections::HashMap;

use wex_compiler::OutputArtifact;

use super::artifact_path::artifact_output_key;

// Quality-lint const: PROJECT_ROUTE_ARTIFACTS.
const PROJECT_ROUTE_ARTIFACTS: [OutputArtifact; 11] = [
    OutputArtifact::Html,
    OutputArtifact::Css,
    OutputArtifact::DeferredCss,
    OutputArtifact::Wasm,
    OutputArtifact::Bindings,
    OutputArtifact::PatchPlan,
    OutputArtifact::PatchBufferCompact,
    OutputArtifact::WasmLoadingManifest,
    OutputArtifact::RuntimeAdapter,
    OutputArtifact::RuntimeAdapterCompact,
    OutputArtifact::BrowserHostAdapter,
];

#[derive(Debug, Clone)]
// Quality-lint struct: ProjectRouteOutputs.
pub(super) struct ProjectRouteOutputs {
    artifacts: Vec<(OutputArtifact, String)>,
    pub(super) report: String,
    pub(super) wasm_build_subdir: String,
}

// Quality-lint function: project_route_outputs.
pub(super) fn project_route_outputs(route_path: &str) -> Result<ProjectRouteOutputs, String> {
    let html = route_html_output(route_path)?;
    let stem = route_output_stem(route_path)?;
    let report = format!("reports/{stem}.report.json");

    let artifacts = PROJECT_ROUTE_ARTIFACTS
        .into_iter()
        .map(|artifact| {
            let output = project_route_artifact_output(artifact, &stem, &html);
            (artifact, output)
        })
        .collect::<Vec<_>>();

    for (artifact, output) in &artifacts {
        artifact_output_key(output, artifact.json_key())?;
    }
    artifact_output_key(&report, "project route report")?;
    artifact_output_key(&stem, "project route wasm build")?;

    Ok(ProjectRouteOutputs {
        artifacts,
        report,
        wasm_build_subdir: stem,
    })
}

// Quality-lint function: reject_duplicate_project_route_outputs.
pub(super) fn reject_duplicate_project_route_outputs<'a>(
    routes: impl IntoIterator<Item = (&'a str, &'a ProjectRouteOutputs)>,
) -> Result<(), String> {
    let mut owners: HashMap<String, String> = HashMap::new();
    for (route_path, outputs) in routes {
        for output in outputs.collision_checked_outputs() {
            let key = artifact_output_key(output, "project route output")?;
            if let Some(existing) = owners.insert(key, route_path.to_string()) {
                return Err(format!(
                    "Wex project config has duplicate route output `{output}` for routes `{existing}` and `{route_path}`."
                ));
            }
        }
    }
    Ok(())
}

// Quality-lint impl block.
impl ProjectRouteOutputs {
    // Quality-lint function: route_artifact_entries.
    pub(super) fn route_artifact_entries(&self) -> impl Iterator<Item = (OutputArtifact, &str)> {
        self.artifacts
            .iter()
            .map(|(artifact, output)| (*artifact, output.as_str()))
    }

    #[cfg(test)]
    // Quality-lint function: output.
    fn output(&self, artifact: OutputArtifact) -> &str {
        self.route_artifact_entries()
            .find(|(candidate, _)| *candidate == artifact)
            .map(|(_, output)| output)
            .expect("route artifact output")
    }

    // Quality-lint function: collision_checked_outputs.
    fn collision_checked_outputs(&self) -> impl Iterator<Item = &str> {
        self.artifacts
            .iter()
            .map(|(_, output)| output.as_str())
            .chain(std::iter::once(self.report.as_str()))
    }
}

// Quality-lint function: project_route_artifact_output.
fn project_route_artifact_output(artifact: OutputArtifact, stem: &str, html: &str) -> String {
    match artifact {
        OutputArtifact::Html => html.to_string(),
        OutputArtifact::Css => format!("assets/{stem}.css"),
        OutputArtifact::DeferredCss => format!("assets/{stem}.deferred.css"),
        OutputArtifact::Wasm => format!("assets/{stem}.wasm"),
        OutputArtifact::Bindings => format!("artifacts/{stem}.bindings.json"),
        OutputArtifact::PatchPlan => format!("artifacts/{stem}.patch.json"),
        OutputArtifact::PatchBufferCompact => format!("artifacts/{stem}.patchc.json"),
        OutputArtifact::WasmLoadingManifest => format!("artifacts/{stem}.wexload.json"),
        OutputArtifact::RuntimeAdapter => format!("artifacts/{stem}.runtime.json"),
        OutputArtifact::RuntimeAdapterCompact => format!("artifacts/{stem}.runtimec.json"),
        OutputArtifact::BrowserHostAdapter => format!("assets/{stem}.host.js"),
        OutputArtifact::Sitemap => {
            unreachable!("PROJECT_ROUTE_ARTIFACTS must not contain sitemap")
        }
    }
}

// Quality-lint function: route_html_output.
fn route_html_output(route_path: &str) -> Result<String, String> {
    if route_path == "/" {
        return Ok("index.html".to_string());
    }
    let route = route_path.trim_start_matches('/');
    if route.is_empty() || route.split('/').any(|segment| segment.is_empty()) {
        return Err(format!("Invalid route path `{route_path}`."));
    }
    Ok(format!("{route}/index.html"))
}

// Quality-lint function: route_output_stem.
fn route_output_stem(route_path: &str) -> Result<String, String> {
    if route_path == "/" {
        return Ok("index".to_string());
    }
    let route = route_path.trim_start_matches('/');
    if route.is_empty() || route.split('/').any(|segment| segment.is_empty()) {
        return Err(format!("Invalid route path `{route_path}`."));
    }
    Ok(route
        .split('/')
        .map(sanitize_route_output_segment)
        .collect::<Vec<_>>()
        .join("/"))
}

// Quality-lint function: sanitize_route_output_segment.
fn sanitize_route_output_segment(segment: &str) -> String {
    segment
        .chars()
        .map(|ch| {
            if ch.is_ascii_alphanumeric() || ch == '-' || ch == '_' {
                ch
            } else {
                '-'
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use wex_compiler::OutputArtifact;

    use super::{project_route_outputs, reject_duplicate_project_route_outputs};

    #[test]
    // Quality-lint function: route_outputs_keep_dash_and_nested_paths_distinct.
    fn route_outputs_keep_dash_and_nested_paths_distinct() {
        let dash = project_route_outputs("/a-b").expect("dash outputs");
        let nested = project_route_outputs("/a/b").expect("nested outputs");

        assert_eq!(dash.output(OutputArtifact::Html), "a-b/index.html");
        assert_eq!(dash.output(OutputArtifact::Css), "assets/a-b.css");
        assert_eq!(dash.report, "reports/a-b.report.json");
        assert_eq!(nested.output(OutputArtifact::Html), "a/b/index.html");
        assert_eq!(nested.output(OutputArtifact::Css), "assets/a/b.css");
        assert_eq!(nested.report, "reports/a/b.report.json");
        reject_duplicate_project_route_outputs([("/a-b", &dash), ("/a/b", &nested)])
            .expect("distinct outputs");
    }

    #[test]
    // Quality-lint function: route_outputs_reject_aliasing_dot_paths.
    fn route_outputs_reject_aliasing_dot_paths() {
        for route in ["/.", "/a/."] {
            assert!(
                project_route_outputs(route).is_err(),
                "{route} should be rejected"
            );
        }
    }

    #[test]
    // Quality-lint function: route_outputs_reject_sanitized_report_collisions.
    fn route_outputs_reject_sanitized_report_collisions() {
        let dash = project_route_outputs("/a-b").expect("dash outputs");
        let star = project_route_outputs("/a*b").expect("star outputs");

        let err = reject_duplicate_project_route_outputs([("/a-b", &dash), ("/a*b", &star)])
            .expect_err("duplicate output");

        assert!(err.contains("duplicate route output"));
        assert!(err.contains("assets/a-b.css"));
    }
}

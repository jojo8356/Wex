use std::{fs, path::Path};

use serde::Serialize;
use wex_compiler::OutputReport;

use super::{
    artifact_path::validate_artifact_output,
    benchmark_runner_scripts::{emit_cdp_runner_script, emit_playwright_runner_script},
    extract_outputs_from_report, parse_json_artifact,
    report_verify::verify_report_json,
    required_outputs, string_at_path,
};

// Quality-lint function: run_benchmark_harness.
pub(super) fn run_benchmark_harness(args: &[String]) -> Result<(), String> {
    let usage =
        "Usage: wexc benchmark-harness --out <dir> [--with-baselines] [--with-framework-baselines] [--with-runner-script] <dist-dir>";
    let mut out_dir = None;
    let mut dist_dir = None;
    let mut with_baselines = false;
    let mut with_framework_baselines = false;
    let mut with_runner_script = false;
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
            "--with-baselines" => {
                with_baselines = true;
                index += 1;
            }
            "--with-framework-baselines" => {
                with_framework_baselines = true;
                index += 1;
            }
            "--with-runner-script" => {
                with_runner_script = true;
                index += 1;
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

    let out_dir = out_dir.ok_or_else(|| usage.to_string())?;
    let dist_dir = dist_dir.ok_or_else(|| usage.to_string())?;
    let report_path = dist_dir.join("report.json");
    let report_text = fs::read_to_string(&report_path)
        .map_err(|err| format!("Cannot read report `{}`: {err}", report_path.display()))?;
    let report_json = parse_json_artifact(&report_text, "report.json")?;
    let outputs = extract_outputs_from_report(&report_json)?;
    let required_outputs = required_outputs(&outputs);
    for output in &required_outputs {
        validate_artifact_output(output, "benchmark harness")?;
    }
    verify_report_json(&report_json)?;

    fs::create_dir_all(&out_dir)
        .map_err(|err| format!("Cannot create benchmark harness directory: {err}"))?;
    for output in &required_outputs {
        copy_harness_artifact(&dist_dir, &out_dir, output)?;
    }
    fs::write(out_dir.join("report.json"), &report_text)
        .map_err(|err| format!("Cannot write benchmark harness report copy: {err}"))?;

    let html_artifact = fs::read_to_string(dist_dir.join(&outputs.html))
        .map_err(|err| format!("Cannot read HTML artifact `{}`: {err}", outputs.html))?;
    let html_fragment = extract_body_fragment(&html_artifact);
    let deferred_css_text =
        fs::read_to_string(dist_dir.join(&outputs.deferred_css)).map_err(|err| {
            format!(
                "Cannot read deferred CSS artifact `{}`: {err}",
                outputs.deferred_css
            )
        })?;
    let has_deferred_css = !deferred_css_text.trim().is_empty();
    let component_name = string_at_path(&report_json, "report.json", &["component", "name"])?;
    let harness = emit_browser_benchmark_harness_html(
        &component_name,
        &outputs,
        &html_fragment,
        has_deferred_css,
    );
    fs::write(out_dir.join("index.html"), harness)
        .map_err(|err| format!("Cannot write benchmark harness index.html: {err}"))?;
    if with_baselines {
        write_benchmark_baselines(&out_dir, &component_name, &outputs, &html_fragment)?;
    }
    if with_framework_baselines {
        write_benchmark_framework_baselines(&out_dir, &component_name, &outputs, &html_fragment)?;
    }
    if with_runner_script {
        fs::write(
            out_dir.join("collect-browser-metrics.mjs"),
            emit_playwright_runner_script(),
        )
        .map_err(|err| format!("Cannot write benchmark runner script: {err}"))?;
        fs::write(
            out_dir.join("collect-browser-metrics-cdp.mjs"),
            emit_cdp_runner_script(),
        )
        .map_err(|err| format!("Cannot write CDP benchmark runner script: {err}"))?;
    }
    fs::write(
        out_dir.join("benchmark-harness.json"),
        emit_benchmark_harness_manifest(
            &component_name,
            &outputs,
            with_baselines,
            with_framework_baselines,
            with_runner_script,
        ),
    )
    .map_err(|err| format!("Cannot write benchmark harness manifest: {err}"))?;

    println!(
        "Wrote benchmark harness -> {}",
        out_dir.canonicalize().unwrap_or(out_dir).display()
    );
    Ok(())
}

// Quality-lint function: write_benchmark_baselines.
fn write_benchmark_baselines(
    out_dir: &Path,
    component_name: &str,
    outputs: &OutputReport,
    html_fragment: &str,
) -> Result<(), String> {
    let baseline_root = out_dir.join("baselines");
    let manual_dir = baseline_root.join("manual-html-css");
    let vanilla_dir = baseline_root.join("vanilla-js-minimal");
    fs::create_dir_all(&manual_dir)
        .map_err(|err| format!("Cannot create manual baseline directory: {err}"))?;
    fs::create_dir_all(&vanilla_dir)
        .map_err(|err| format!("Cannot create vanilla baseline directory: {err}"))?;

    fs::write(
        manual_dir.join("index.html"),
        emit_manual_html_css_baseline(component_name, outputs, html_fragment),
    )
    .map_err(|err| format!("Cannot write manual baseline: {err}"))?;
    fs::write(
        vanilla_dir.join("index.html"),
        emit_vanilla_js_minimal_baseline(component_name, outputs, html_fragment),
    )
    .map_err(|err| format!("Cannot write vanilla JS baseline: {err}"))?;
    Ok(())
}

// Quality-lint function: write_benchmark_framework_baselines.
fn write_benchmark_framework_baselines(
    out_dir: &Path,
    component_name: &str,
    outputs: &OutputReport,
    html_fragment: &str,
) -> Result<(), String> {
    let baseline_root = out_dir.join("baselines");
    let react_dir = baseline_root.join("react-hydrated-shell");
    let svelte_dir = baseline_root.join("svelte-compiled-shell");
    fs::create_dir_all(&react_dir)
        .map_err(|err| format!("Cannot create React baseline directory: {err}"))?;
    fs::create_dir_all(&svelte_dir)
        .map_err(|err| format!("Cannot create Svelte baseline directory: {err}"))?;

    fs::write(
        react_dir.join("index.html"),
        emit_react_hydrated_shell_baseline(component_name, outputs, html_fragment),
    )
    .map_err(|err| format!("Cannot write React baseline: {err}"))?;
    fs::write(
        svelte_dir.join("index.html"),
        emit_svelte_compiled_shell_baseline(component_name, outputs, html_fragment),
    )
    .map_err(|err| format!("Cannot write Svelte baseline: {err}"))?;
    Ok(())
}

// Quality-lint function: copy_harness_artifact.
fn copy_harness_artifact(dist_dir: &Path, out_dir: &Path, output: &str) -> Result<(), String> {
    if output.is_empty() {
        return Ok(());
    }

    let source = dist_dir.join(output);
    let dest = out_dir.join(output);
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)
            .map_err(|err| format!("Cannot create harness artifact directory: {err}"))?;
    }
    fs::copy(&source, &dest)
        .map_err(|err| format!("Cannot copy harness artifact `{}`: {err}", source.display()))?;
    Ok(())
}

// Quality-lint function: extract_body_fragment.
fn extract_body_fragment(html: &str) -> String {
    let Some(body_start_tag) = html.find("<body>") else {
        return html.to_string();
    };
    let body_start = body_start_tag + "<body>".len();
    let Some(body_end_offset) = html[body_start..].find("</body>") else {
        return remove_wex_runtime_bootstrap_script(&html[body_start..]);
    };
    remove_wex_runtime_bootstrap_script(&html[body_start..body_start + body_end_offset])
}

// Quality-lint function: remove_wex_runtime_bootstrap_script.
fn remove_wex_runtime_bootstrap_script(html: &str) -> String {
    let Some(marker) = html.find(r#" data-wex-runtime-bootstrap="true""#) else {
        return html.to_string();
    };
    let Some(script_start) = html[..marker].rfind("<script") else {
        return html.to_string();
    };
    let Some(script_end_offset) = html[marker..].find("</script>") else {
        return html.to_string();
    };
    let script_end = marker + script_end_offset + "</script>".len();
    let mut stripped = String::new();
    stripped.push_str(&html[..script_start]);
    stripped.push_str(&html[script_end..]);
    stripped
}

// Quality-lint function: emit_browser_benchmark_harness_html.
fn emit_browser_benchmark_harness_html(
    component_name: &str,
    outputs: &OutputReport,
    html_fragment: &str,
    has_deferred_css: bool,
) -> String {
    let deferred_css_loader = if has_deferred_css {
        format!(
            r#"  const loadDeferredCss = () => {{
    // Quality-lint const: link.
        const link = document.createElement("link");
    link.rel = "stylesheet";
    link.href = "./{}";
    document.head.appendChild(link);
  }};
"#,
            escape_js_string(&outputs.deferred_css)
        )
    } else {
        String::new()
    };
    let deferred_css_call = if has_deferred_css {
        "    loadDeferredCss();\n"
    } else {
        ""
    };
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="wex-benchmark-role" content="tooling-only">
  <title>Wex Benchmark - {title}</title>
  <link rel="stylesheet" href="./{css}">
</head>
<body>
  <main id="wex-root">
{html}
  </main>
  <script data-wex-benchmark-tooling="true">
(() => {{
  // Quality-lint const: result.
    const result = {{
    schema_version: "wex.browser-benchmark.v1",
    component_name: "{component_name}",
    tooling_js: true,
    application_js: false,
    metrics: {{
      navigation_start_ms: performance.timeOrigin,
      fcp_ms: null,
      lcp_ms: null,
      cls: 0,
      long_task_count: 0,
      host_adapter_download_ms: null,
      host_adapter_lazy_trigger: null,
      host_adapter_dom_patch_applied: null,
      wasm_download_compile_instantiate_ms: null,
      wasm_lazy_trigger: null
    }}
  }};
  window.__WEX_BENCHMARK_RESULT = result;
  let resolveFirstContentfulPaint;
  // Quality-lint const: firstContentfulPaint.
    const firstContentfulPaint = new Promise((resolve) => {{
    resolveFirstContentfulPaint = resolve;
  }});
  let firstContentfulPaintResolved = false;
  // Quality-lint const: markFirstContentfulPaint.
    const markFirstContentfulPaint = () => {{
    if (!firstContentfulPaintResolved) {{
      firstContentfulPaintResolved = true;
      resolveFirstContentfulPaint();
    }}
  }};
  try {{
    new PerformanceObserver((list) => {{
      for (const entry of list.getEntries()) {{
        if (entry.name === "first-contentful-paint") {{
          result.metrics.fcp_ms = entry.startTime;
          markFirstContentfulPaint();
        }}
      }}
    }}).observe({{ type: "paint", buffered: true }});
    new PerformanceObserver((list) => {{
      // Quality-lint const: entries.
            const entries = list.getEntries();
      // Quality-lint const: last.
            const last = entries[entries.length - 1];
      if (last) result.metrics.lcp_ms = last.startTime;
    }}).observe({{ type: "largest-contentful-paint", buffered: true }});
    new PerformanceObserver((list) => {{
      for (const entry of list.getEntries()) {{
        if (!entry.hadRecentInput) result.metrics.cls += entry.value;
      }}
    }}).observe({{ type: "layout-shift", buffered: true }});
    new PerformanceObserver((list) => {{
      result.metrics.long_task_count += list.getEntries().length;
    }}).observe({{ type: "longtask", buffered: true }});
  }} catch (_err) {{}}
  window.addEventListener("load", () => {{
    setTimeout(markFirstContentfulPaint, 250);
  }}, {{ once: true }});
  let hostAdapterReady = null;
  // Quality-lint const: loadHostAdapter.
    const loadHostAdapter = (trigger) => {{
    if (hostAdapterReady) return hostAdapterReady;
    result.metrics.host_adapter_lazy_trigger = trigger;
    // Quality-lint const: start.
        const start = performance.now();
    hostAdapterReady = new Promise((resolve, reject) => {{
      // Quality-lint const: script.
            const script = document.createElement("script");
      script.src = "./{browser_host_adapter}";
      script.defer = true;
      script.dataset.wexBrowserHostAdapter = "declared";
      script.onload = () => {{
        result.metrics.host_adapter_download_ms = performance.now() - start;
        // Quality-lint const: adapter.
                const adapter = globalThis.__WEX_BROWSER_HOST_ADAPTER__ || null;
        if (adapter && typeof adapter.init === "function") {{
          Promise.resolve(adapter.init({{
            root: document.getElementById("wex-root"),
            wasmReady: () => wasmReady || Promise.resolve(null)
          }})).then(() => resolve(adapter), reject);
        }} else {{
          resolve(adapter);
        }}
      }};
      script.onerror = () => reject(new Error("Wex host adapter failed to load"));
      document.head.appendChild(script);
    }}).catch((err) => {{
      result.host_adapter_error = String(err && err.message || err);
      throw err;
    }});
    return hostAdapterReady;
  }};
  let wasmReady = null;
  let wasmExports = null;
  // Quality-lint const: instantiate.
    const instantiate = (trigger) => {{
    if (wasmReady) return wasmReady;
    result.metrics.wasm_lazy_trigger = trigger;
    // Quality-lint const: start.
        const start = performance.now();
    wasmReady = (async () => {{
      try {{
        // Quality-lint const: adapter.
                const adapter = await loadHostAdapter(trigger);
        let instantiated;
        if (WebAssembly.instantiateStreaming) {{
          instantiated = await WebAssembly.instantiateStreaming(fetch("./{wasm}"), {{}});
        }} else {{
          // Quality-lint const: bytes.
                    const bytes = await fetch("./{wasm}").then((response) => response.arrayBuffer());
          instantiated = await WebAssembly.instantiate(bytes, {{}});
        }}
        if (instantiated.instance) {{
          wasmExports = instantiated.instance.exports;
        }} else {{
          wasmExports = instantiated.exports;
        }}
        window.__WEX_WASM_EXPORTS = wasmExports;
        window.__WEX_WASM_MEMORY = wasmExports && wasmExports.memory;
        if (adapter && typeof adapter.init === "function") {{
          await adapter.init({{
            root: document.getElementById("wex-root"),
            wasmReady: () => wasmReady || Promise.resolve(null),
            wasmExports
          }});
        }}
        result.metrics.wasm_download_compile_instantiate_ms = performance.now() - start;
      }} catch (err) {{
        result.wasm_error = String(err && err.message || err);
      }}
    }})();
    return wasmReady;
  }};
  window.__WEX_WASM_READY = () => wasmReady || Promise.resolve(null);
  // Quality-lint const: armWasmTrigger.
    const armWasmTrigger = (eventName) => {{
    window.addEventListener(eventName, () => {{
      void instantiate(eventName);
    }}, {{ once: true, capture: true, passive: true }});
  }};
  ["pointerdown", "focusin", "click"].forEach(armWasmTrigger);
{deferred_css_loader}
  firstContentfulPaint.then(() => {{
{deferred_css_call}
  }});
}})();
  </script>
</body>
</html>
"#,
        title = escape_html(component_name),
        component_name = escape_js_string(component_name),
        css = escape_html(&outputs.css),
        browser_host_adapter = escape_js_string(&outputs.browser_host_adapter),
        deferred_css_loader = deferred_css_loader,
        deferred_css_call = deferred_css_call,
        wasm = escape_js_string(&outputs.wasm),
        html = indent_html_fragment(html_fragment),
    )
}

// Quality-lint function: emit_benchmark_harness_manifest.
fn emit_benchmark_harness_manifest(
    component_name: &str,
    outputs: &OutputReport,
    with_baselines: bool,
    with_framework_baselines: bool,
    with_runner_script: bool,
) -> String {
    let mut baselines = Vec::new();
    if with_baselines {
        baselines.push(BenchmarkBaselineManifest {
            name: "manual-html-css",
            entrypoint: "baselines/manual-html-css/index.html",
            application_js: false,
            framework: None,
            hydration: None,
        });
        baselines.push(BenchmarkBaselineManifest {
            name: "vanilla-js-minimal",
            entrypoint: "baselines/vanilla-js-minimal/index.html",
            application_js: true,
            framework: None,
            hydration: None,
        });
    }
    if with_framework_baselines {
        baselines.push(BenchmarkBaselineManifest {
            name: "react-hydrated-shell",
            entrypoint: "baselines/react-hydrated-shell/index.html",
            application_js: true,
            framework: Some("react"),
            hydration: Some("shell"),
        });
        baselines.push(BenchmarkBaselineManifest {
            name: "svelte-compiled-shell",
            entrypoint: "baselines/svelte-compiled-shell/index.html",
            application_js: true,
            framework: Some("svelte"),
            hydration: Some("compiled-shell"),
        });
    }
    let runner = if with_runner_script {
        Some(BenchmarkRunnerManifest {
            kind: "playwright",
            entrypoint: "collect-browser-metrics.mjs",
            tooling_js: true,
            npm_dependencies: None,
        })
    } else {
        None
    };
    let fallback_runner = if with_runner_script {
        Some(BenchmarkRunnerManifest {
            kind: "chromium-cdp",
            entrypoint: "collect-browser-metrics-cdp.mjs",
            tooling_js: true,
            npm_dependencies: Some(Vec::new()),
        })
    } else {
        None
    };
    serde_json::to_string(&BenchmarkHarnessManifest {
        schema_version: "wex.benchmark-harness.v1",
        component_name,
        tooling_js: true,
        application_js: false,
        host_adapter_js: true,
        host_adapter_loading: "defer_until_interactive",
        entrypoint: "index.html",
        artifacts: BenchmarkHarnessArtifactsManifest {
            html: &outputs.html,
            css: &outputs.css,
            deferred_css: &outputs.deferred_css,
            wasm: &outputs.wasm,
            bindings: &outputs.bindings,
            patch_plan: &outputs.patch_plan,
            patch_buffer_compact: &outputs.patch_buffer_compact,
            wasm_loading_manifest: &outputs.wasm_loading_manifest,
            runtime_adapter: &outputs.runtime_adapter,
            runtime_adapter_compact: &outputs.runtime_adapter_compact,
            browser_host_adapter: &outputs.browser_host_adapter,
            report: "report.json",
        },
        baselines,
        runner,
        fallback_runner,
    })
    .expect("serializing benchmark harness manifest should not fail")
}

#[derive(Serialize)]
// Quality-lint struct: BenchmarkHarnessManifest.
struct BenchmarkHarnessManifest<'a> {
    schema_version: &'a str,
    component_name: &'a str,
    tooling_js: bool,
    application_js: bool,
    host_adapter_js: bool,
    host_adapter_loading: &'a str,
    entrypoint: &'a str,
    artifacts: BenchmarkHarnessArtifactsManifest<'a>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    baselines: Vec<BenchmarkBaselineManifest<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    runner: Option<BenchmarkRunnerManifest<'a>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    fallback_runner: Option<BenchmarkRunnerManifest<'a>>,
}

#[derive(Serialize)]
// Quality-lint struct: BenchmarkHarnessArtifactsManifest.
struct BenchmarkHarnessArtifactsManifest<'a> {
    html: &'a str,
    css: &'a str,
    deferred_css: &'a str,
    wasm: &'a str,
    bindings: &'a str,
    patch_plan: &'a str,
    patch_buffer_compact: &'a str,
    wasm_loading_manifest: &'a str,
    runtime_adapter: &'a str,
    runtime_adapter_compact: &'a str,
    browser_host_adapter: &'a str,
    report: &'a str,
}

#[derive(Serialize)]
// Quality-lint struct: BenchmarkBaselineManifest.
struct BenchmarkBaselineManifest<'a> {
    name: &'a str,
    entrypoint: &'a str,
    application_js: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    framework: Option<&'a str>,
    #[serde(skip_serializing_if = "Option::is_none")]
    hydration: Option<&'a str>,
}

#[derive(Serialize)]
// Quality-lint struct: BenchmarkRunnerManifest.
struct BenchmarkRunnerManifest<'a> {
    kind: &'a str,
    entrypoint: &'a str,
    tooling_js: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    npm_dependencies: Option<Vec<&'a str>>,
}

// Quality-lint function: emit_manual_html_css_baseline.
fn emit_manual_html_css_baseline(
    component_name: &str,
    outputs: &OutputReport,
    html_fragment: &str,
) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="wex-benchmark-baseline" content="manual-html-css">
  <title>Manual HTML/CSS Baseline - {title}</title>
  <link rel="stylesheet" href="../../{css}">
</head>
<body>
  <main id="manual-root">
{html}
  </main>
</body>
</html>
"#,
        title = escape_html(component_name),
        css = escape_html(&outputs.css),
        html = indent_html_fragment(html_fragment),
    )
}

// Quality-lint function: emit_vanilla_js_minimal_baseline.
fn emit_vanilla_js_minimal_baseline(
    component_name: &str,
    outputs: &OutputReport,
    html_fragment: &str,
) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="wex-benchmark-baseline" content="vanilla-js-minimal">
  <title>Vanilla JS Baseline - {title}</title>
  <link rel="stylesheet" href="../../{css}">
</head>
<body>
  <main id="vanilla-root">
{html}
  </main>
  <script data-baseline-application-js="true">
(() => {{
  // Quality-lint const: root.
    const root = document.getElementById("vanilla-root");
  // Quality-lint const: button.
    let button = null;
    if (root) {{
      button = root.querySelector("button:not([disabled])");
    }}
  if (button) {{
    button.addEventListener("click", () => {{
      document.documentElement.dataset.lastBaselineAction = "cart.add";
    }}, {{ passive: true }});
  }}
}})();
  </script>
</body>
</html>
"#,
        title = escape_html(component_name),
        css = escape_html(&outputs.css),
        html = indent_html_fragment(html_fragment),
    )
}

// Quality-lint function: emit_react_hydrated_shell_baseline.
fn emit_react_hydrated_shell_baseline(
    component_name: &str,
    outputs: &OutputReport,
    html_fragment: &str,
) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="wex-benchmark-baseline" content="react-hydrated-shell">
  <title>React Hydrated Shell Baseline - {title}</title>
  <link rel="stylesheet" href="../../{css}">
</head>
<body>
  <main id="react-root">
{html}
  </main>
  <script type="module" data-baseline-application-js="true" data-framework-baseline="react">
import React from "https://esm.sh/react@18.3.1";
import {{ hydrateRoot }} from "https://esm.sh/react-dom@18.3.1/client";

function propsFromAttributes(element) {{
  // Quality-lint const: props.
    const props = {{}};
  for (const attribute of element.attributes) {{
    if (attribute.name === "class") {{
      props.className = attribute.value;
    }} else if (attribute.name === "style") {{
      props.style = Object.fromEntries(attribute.value.split(";").filter(Boolean).map((declaration) => {{
        const [property, ...rawValue] = declaration.split(":");
        return [property.trim().replace(/-([a-z])/g, (_, char) => char.toUpperCase()), rawValue.join(":").trim()];
      }}));
    }} else {{
      props[attribute.name] = attribute.value;
    }}
  }}
  return props;
}}

function nodeToReact(node, key) {{
  if (node.nodeType === Node.TEXT_NODE) {{
    return node.textContent;
  }}
  if (node.nodeType !== Node.ELEMENT_NODE) {{
    return null;
  }}
  return React.createElement(
    node.tagName.toLowerCase(),
    {{ ...propsFromAttributes(node), key }},
    ...Array.from(node.childNodes).map((child, index) => nodeToReact(child, index)).filter(Boolean)
  );
}}

// Quality-lint const: root.
const root = document.getElementById("react-root");
if (root) {{
  // Quality-lint const: app.
    const app = React.createElement(
    React.Fragment,
    null,
    ...Array.from(root.childNodes).map((child, index) => nodeToReact(child, index)).filter(Boolean)
  );
  window.__WEX_REACT_BASELINE_ROOT = hydrateRoot(root, app);
  // Quality-lint const: button.
    const button = root.querySelector("button:not([disabled])");
  if (button) {{
    button.addEventListener("click", () => {{
      document.documentElement.dataset.lastBaselineAction = "react.cart.add";
    }}, {{ passive: true }});
  }}
}}
  </script>
</body>
</html>
"#,
        title = escape_html(component_name),
        css = escape_html(&outputs.css),
        html = indent_html_fragment(html_fragment),
    )
}

// Quality-lint function: emit_svelte_compiled_shell_baseline.
fn emit_svelte_compiled_shell_baseline(
    component_name: &str,
    outputs: &OutputReport,
    html_fragment: &str,
) -> String {
    format!(
        r#"<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="wex-benchmark-baseline" content="svelte-compiled-shell">
  <title>Svelte Compiled Shell Baseline - {title}</title>
  <link rel="stylesheet" href="../../{css}">
</head>
<body>
  <main id="svelte-root">
{html}
  </main>
  <script type="module" data-baseline-application-js="true" data-framework-baseline="svelte">
class ProductCardCompiledShell {{
  constructor(target) {{
    this.target = target;
    this.button = null;
    if (target) {{
      this.button = target.querySelector("button:not([disabled])");
    }}
    this.onClick = () => {{
      document.documentElement.dataset.lastBaselineAction = "svelte.cart.add";
    }};
    if (this.button) {{
      this.button.addEventListener("click", this.onClick, {{ passive: true }});
    }}
  }}

  $destroy() {{
    if (this.button) {{
      this.button.removeEventListener("click", this.onClick);
    }}
  }}
}}

window.__WEX_SVELTE_BASELINE = new ProductCardCompiledShell(document.getElementById("svelte-root"));
  </script>
</body>
</html>
"#,
        title = escape_html(component_name),
        css = escape_html(&outputs.css),
        html = indent_html_fragment(html_fragment),
    )
}

// Quality-lint function: indent_html_fragment.
fn indent_html_fragment(fragment: &str) -> String {
    fragment
        .lines()
        .map(|line| format!("    {line}"))
        .collect::<Vec<_>>()
        .join("\n")
}

// Quality-lint function: escape_html.
fn escape_html(value: &str) -> String {
    value
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

// Quality-lint function: escape_js_string.
fn escape_js_string(value: &str) -> String {
    value
        .replace('\\', "\\\\")
        .replace('"', "\\\"")
        .replace('\n', "\\n")
        .replace('\r', "\\r")
}

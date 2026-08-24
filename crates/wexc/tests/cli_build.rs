#[path = "support/fixtures.rs"]
mod fixtures;
#[path = "support/json_fields.rs"]
mod json_fields;
#[path = "support/temp_dir.rs"]
mod temp_dir_support;
#[path = "support/temp_source.rs"]
mod temp_source_support;

use std::{fs, process::Command};

use fixtures::{fixture, workspace_root};
use json_fields::extract_u64_field;
use temp_dir_support::temp_dir;
use temp_source_support::temp_source;

#[test]
// Quality-lint function: build_command_writes_product_card_artifacts.
fn build_command_writes_product_card_artifacts() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-build-product-card");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(output.status.success());
    assert!(out_dir.join("ProductCard.html").is_file());
    assert!(out_dir.join("sitemap-index.xml").is_file());
    assert!(out_dir.join("ProductCard.css").is_file());
    assert!(out_dir.join("ProductCard.deferred.css").is_file());
    assert!(out_dir.join("ProductCard.wasm").is_file());
    assert!(out_dir.join("ProductCard.bindings.json").is_file());
    assert!(out_dir.join("ProductCard.patch.json").is_file());
    assert!(out_dir.join("ProductCard.patchc.json").is_file());
    assert!(out_dir.join("ProductCard.wexload.json").is_file());
    assert!(out_dir.join("ProductCard.runtime.json").is_file());
    assert!(out_dir.join("ProductCard.runtimec.json").is_file());
    assert!(out_dir.join("ProductCard.host.js").is_file());
    assert!(out_dir.join("ProductCard.bootstrap.js").is_file());
    assert!(out_dir.join("report.json").is_file());
    assert!(!out_dir.join(".wex-artifact-staging").exists());
    assert!(!out_dir.join(".wex-wasm-build").exists());

    let html = fs::read_to_string(out_dir.join("ProductCard.html")).expect("html");
    assert!(html.contains(r#"<link rel="stylesheet" href="./ProductCard.css">"#));
    assert!(html.contains(r#"data-wex-runtime-bootstrap="true""#));
    assert!(html.contains(r#"src="./ProductCard.bootstrap.js""#));
    assert!(html.contains(r#"data-wex-host="./ProductCard.host.js""#));
    assert!(html.contains(r#"data-wex-wasm="./ProductCard.wasm""#));
    assert!(html.contains(r#"data-wex-runtime="./ProductCard.runtimec.json""#));
    assert!(html.contains(r#"data-wex-patch="./ProductCard.patchc.json""#));
    assert!(!html.contains("await import("));

    let report = fs::read_to_string(out_dir.join("report.json")).expect("report");
    assert!(report.contains(r#""schema_version":"wex.report.v1""#));
    assert!(report.contains(r#""js_dependency":[]"#));
    assert!(report.contains(r#""js_dependency_bytes":0"#));
    assert!(report.contains(r#""performance":{"#));
    assert!(report.contains(r#""js_bytes":0"#));
    assert!(report.contains(r#""patch_plan":"ProductCard.patch.json""#));
    assert!(report.contains(r#""sitemap":"sitemap-index.xml""#));
    assert!(report.contains(r#""patch_buffer_compact":"ProductCard.patchc.json""#));
    assert!(report.contains(r#""deferred_css":"ProductCard.deferred.css""#));
    assert!(report.contains(r#""wasm_loading_manifest":"ProductCard.wexload.json""#));
    assert!(report.contains(r#""runtime_adapter":"ProductCard.runtime.json""#));
    assert!(report.contains(r#""runtime_adapter_compact":"ProductCard.runtimec.json""#));
    assert!(report.contains(r#""browser_host_adapter":"ProductCard.host.js""#));
    assert!(report.contains(r#""critical_css_bytes":"#));
    assert!(report.contains(r#""wasm_blocks_first_render":false"#));
    assert!(report.contains(r#""host_boundary_call_sites":1"#));
    assert!(report.contains(r#""image":"https://wex.dev/og/product-card.png""#));
    assert!(report.contains(r#""social_preview_static":true"#));
    let wasm_bytes = extract_u64_field(&report, "wasm_bytes");
    assert!(wasm_bytes > 0, "expected nonzero wasm bytes in report");

    let bindings = fs::read_to_string(out_dir.join("ProductCard.bindings.json")).expect("bindings");
    assert!(bindings.contains(r#""name":"click.event""#));
    assert!(bindings.contains(r#""name":"dom.handle""#));
    assert!(bindings.contains(r#""name":"dom.apply_patch_batch""#));
    assert!(bindings.contains(r#""name":"component.unmount""#));
    assert!(bindings.contains(r#""approved_by_architecture":true"#));

    let sitemap = fs::read_to_string(out_dir.join("sitemap-index.xml")).expect("sitemap");
    assert!(sitemap.starts_with(r#"<?xml version="1.0" encoding="UTF-8"?>"#));
    assert!(sitemap.contains(r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#));
    assert!(sitemap.contains("<loc>https://wex.dev/products/product-card</loc>"));

    let patch = fs::read_to_string(out_dir.join("ProductCard.patch.json")).expect("patch");
    assert!(patch.contains(r#""batching_strategy":"single_host_call_per_interaction""#));
    assert!(patch.contains(r#""host_binding":"dom.apply_patch_batch""#));

    let loading =
        fs::read_to_string(out_dir.join("ProductCard.wexload.json")).expect("wasm loading");
    assert!(loading.contains(r#""instantiate":"instantiateStreaming""#));
    assert!(loading.contains(r#""mime":"application/wasm""#));
    assert!(loading.contains(r#""blocks_first_render":false"#));
    assert!(loading.contains(
        r#""trigger_events":["pointerdown","focusin","click","input","change","submit"]"#
    ));
    assert!(loading.contains(r#""readiness_contract":"wasm_ready_before_handler_dispatch""#));

    let runtime =
        fs::read_to_string(out_dir.join("ProductCard.runtime.json")).expect("runtime adapter");
    assert!(runtime.contains(r#""schema_version":"wex.runtime-adapter.v1""#));
    assert!(runtime.contains(r#""core_js_required":false"#));
    assert!(runtime.contains(r#""phases":["attach_listeners","ensure_wasm_ready","dispatch_handler","apply_patch_batch","cleanup_listeners"]"#));
    assert!(runtime.contains(r#""readiness_contract":"wasm_ready_before_handler_dispatch""#));

    let runtime_compact =
        fs::read_to_string(out_dir.join("ProductCard.runtimec.json")).expect("compact runtime");
    assert!(runtime_compact.contains(r#""v":1"#));
    assert!(runtime_compact.contains(r#""c":"ProductCard""#));
    assert!(runtime_compact.contains(r#""l":[["#));
    assert!(runtime_compact.len() < runtime.len());

    let host = fs::read_to_string(out_dir.join("ProductCard.host.js")).expect("host adapter");
    assert!(host.contains("@wex-browser-host-adapter"));
    assert!(host.contains("schema_version: wex.browser-host-adapter.v1"));
    assert!(host.contains("core_js_required: false"));
    assert!(host.contains(r#"host_module: "wex_browser_host""#));
    assert!(host.contains("globalThis.__WEX_BROWSER_HOST_ADAPTER__"));
    assert!(!host.contains("dom_apply_keyed_list_patch"));
    assert!(!host.contains("insertBefore"));
    assert!(!host.contains("replaceWith"));
    assert!(host.contains("async bootstrap"));
    assert!(host.contains("instantiateWasm"));
    assert!(!host.contains("buffers"));
    assert!(!host.contains("loadJson"));
    assert!(!host.contains("runtimec.json"));
    assert!(!host.contains("patchc.json"));
    assert!(host.contains("set_attribute"));
    assert!(
        host.len() <= 7000,
        "expected bounded formatted host adapter"
    );
}

#[test]
// Quality-lint function: build_command_production_profile_writes_only_public_runtime_artifacts.
fn build_command_production_profile_writes_only_public_runtime_artifacts() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-build-product-card-production");
    let dev_output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run dev wexc build");
    assert!(
        dev_output.status.success(),
        "{}",
        String::from_utf8_lossy(&dev_output.stderr)
    );
    assert!(out_dir.join("ProductCard.bindings.json").is_file());

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--profile")
        .arg("production")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("ProductCard.html").is_file());
    assert!(out_dir.join("ProductCard.css").is_file());
    assert!(out_dir.join("ProductCard.wasm").is_file());
    assert!(!out_dir.join("ProductCard.patchc.json").exists());
    assert!(out_dir.join("ProductCard.runtimec.json").is_file());
    assert!(out_dir.join("wex.host.js").is_file());
    assert!(out_dir.join("wex.host.js.gz").is_file());
    assert!(out_dir.join("wex.host.js.br").is_file());
    assert!(!out_dir.join("wex.bootstrap.js").exists());
    assert!(!out_dir.join("wex.bootstrap.js.gz").exists());
    assert!(!out_dir.join("wex.bootstrap.js.br").exists());
    assert!(out_dir.join("report.json").is_file());
    assert!(out_dir.join("sitemap-index.xml").is_file());
    assert!(!out_dir.join(".wex-wasm-build").exists());

    assert!(!out_dir.join("ProductCard.deferred.css").exists());
    assert!(!out_dir.join("ProductCard.bindings.json").exists());
    assert!(!out_dir.join("ProductCard.patch.json").exists());
    assert!(!out_dir.join("ProductCard.wexload.json").exists());
    assert!(!out_dir.join("ProductCard.runtime.json").exists());

    let report = fs::read_to_string(out_dir.join("report.json")).expect("report");
    assert!(report.contains(r#""deferred_css":"""#));
    assert!(report.contains(r#""bindings":"""#));
    assert!(report.contains(r#""patch_plan":"""#));
    assert!(report.contains(r#""wasm_loading_manifest":"""#));
    assert!(report.contains(r#""runtime_adapter":"""#));
    assert!(report.contains(r#""patch_buffer_compact":"ProductCard.runtimec.json""#));
    assert!(report.contains(r#""runtime_adapter_compact":"ProductCard.runtimec.json""#));
    assert!(report.contains(r#""browser_host_adapter":"wex.host.js""#));

    let html = fs::read_to_string(out_dir.join("ProductCard.html")).expect("production html");
    let css = fs::read_to_string(out_dir.join("ProductCard.css")).expect("production css");
    assert!(!html.contains('\n'));
    assert!(html.contains("data-wex-runtime-bootstrap=true"));
    assert!(html.contains("data-wex-runtime=./ProductCard.runtimec.json"));
    assert!(html.contains("data-wex-patch=./ProductCard.runtimec.json"));
    assert!(!html.contains("src=./wex.bootstrap.js"));
    assert!(!html.contains("type=module>>"));
    assert!(html.contains("import(documentUrl(script.dataset.wexHost))"));
    assert!(!css.contains('\n'));
    assert!(!css.contains(" {\n"));
    assert!(css.contains(".productCard{"));

    let runtime =
        fs::read_to_string(out_dir.join("ProductCard.runtimec.json")).expect("compact runtime");
    assert!(runtime.contains(r#""v":1"#));
    assert!(runtime.contains(r#""b":["#));

    let verify = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
}

#[test]
// Quality-lint function: build_command_production_profile_fuses_full_host_manifests.
fn build_command_production_profile_fuses_full_host_manifests() {
    let source = workspace_root().join("benchmarks/official/wex/form-validation.wex");
    let out_dir = temp_dir("wexc-build-fused-full-host");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--profile")
        .arg("production")
        .arg("--out")
        .arg(&out_dir)
        .arg(&source)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("NewsletterForm.runtimec.json").is_file());
    assert!(!out_dir.join("NewsletterForm.patchc.json").exists());
    assert!(out_dir.join("wex.bootstrap.js").is_file());
    assert!(out_dir.join("wex.bootstrap.js.gz").is_file());
    assert!(out_dir.join("wex.bootstrap.js.br").is_file());

    let report = fs::read_to_string(out_dir.join("report.json")).expect("report");
    assert!(report.contains(r#""patch_buffer_compact":"NewsletterForm.runtimec.json""#));
    assert!(report.contains(r#""runtime_adapter_compact":"NewsletterForm.runtimec.json""#));

    let html = fs::read_to_string(out_dir.join("NewsletterForm.html")).expect("html");
    assert!(html.contains("src=./wex.bootstrap.js"));
    assert!(html.contains("data-wex-runtime=./NewsletterForm.runtimec.json"));
    assert!(html.contains("data-wex-patch=./NewsletterForm.runtimec.json"));
    assert!(!html.contains("await import("));

    let runtime =
        fs::read_to_string(out_dir.join("NewsletterForm.runtimec.json")).expect("compact runtime");
    assert!(runtime.contains(r#""d":[["#));
    assert!(runtime.contains(r#""b":["#));

    let verify = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
}

#[test]
// Quality-lint function: build_command_production_profile_skips_empty_css.
fn build_command_production_profile_skips_empty_css() {
    let source = workspace_root().join("benchmarks/official/wex/input-counter.wex");
    let out_dir = temp_dir("wexc-build-empty-css-production");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--profile")
        .arg("production")
        .arg("--out")
        .arg(&out_dir)
        .arg(&source)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(!out_dir.join("InputCounter.css").exists());
    assert!(!out_dir.join("InputCounter.css.gz").exists());
    assert!(!out_dir.join("InputCounter.css.br").exists());

    let html = fs::read_to_string(out_dir.join("InputCounter.html")).expect("html");
    assert!(!html.contains(r#"<link rel="stylesheet""#));

    let report = fs::read_to_string(out_dir.join("report.json")).expect("report");
    assert!(report.contains(r#""css":"""#));
    assert!(report.contains(r#""css_bytes":0"#));
    assert!(report.contains(r#""critical_css_bytes":0"#));
    assert!(report.contains(r#""render_blocking_css_bytes":0"#));

    let verify = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify strict");
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
}

#[test]
// Quality-lint function: build_command_rejects_unknown_profile.
fn build_command_rejects_unknown_profile() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-build-unknown-profile");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--profile")
        .arg("tiny")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr)
        .contains("Invalid --profile value `tiny`. Expected `dev` or `production`."));
}

#[test]
// Quality-lint function: build_command_site_derives_canonical_for_page_without_explicit_canonical.
fn build_command_site_derives_canonical_for_page_without_explicit_canonical() {
    let fixture = fixture("ProductList.wex");
    let out_dir = temp_dir("wexc-build-site-canonical");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--site")
        .arg("https://example.com/")
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let html = fs::read_to_string(out_dir.join("ProductList.html")).expect("html");
    assert!(html.contains(r#"<link rel="canonical" href="https://example.com/ProductList">"#));
    assert!(html.contains(r#"<meta property="og:url" content="https://example.com/ProductList">"#));

    let sitemap = fs::read_to_string(out_dir.join("sitemap-index.xml")).expect("sitemap");
    assert!(sitemap.contains("<loc>https://example.com/ProductList</loc>"));

    let report = fs::read_to_string(out_dir.join("report.json")).expect("report");
    assert!(report.contains(r#""canonical":"https://example.com/ProductList""#));

    let verify = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify");
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );
}

#[test]
// Quality-lint function: build_command_rejects_relative_canonical.
fn build_command_rejects_relative_canonical() {
    let source = temp_source(
        "relative-canonical",
        r#"seo RelativeCanonical { title: "Bad" canonical: "/bad" } client component RelativeCanonical() { view { article() { text("bad") } } }"#,
    );
    let out_dir = temp_dir("wexc-build-relative-canonical");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&source)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("SEO canonical URL `/bad` must be an absolute http(s) URL"));
}

#[test]
// Quality-lint function: build_command_rejects_fragment_canonical.
fn build_command_rejects_fragment_canonical() {
    let source = temp_source(
        "fragment-canonical",
        r##"seo FragmentCanonical { title: "Bad" canonical: "https://example.com/page#bad" } client component FragmentCanonical() { view { article() { text("bad") } } }"##,
    );
    let out_dir = temp_dir("wexc-build-fragment-canonical");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&source)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr
        .contains("SEO canonical URL `https://example.com/page#bad` must not include a fragment"));
}

#[test]
// Quality-lint function: build_command_writes_static_product_list_without_wasm_or_host_adapter.
fn build_command_writes_static_product_list_without_wasm_or_host_adapter() {
    let fixture = fixture("ProductList.wex");
    let out_dir = temp_dir("wexc-build-static-product-list");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("ProductList.html").is_file());
    assert!(out_dir.join("sitemap-index.xml").is_file());
    assert!(out_dir.join("ProductList.css").is_file());
    assert!(out_dir.join("ProductList.deferred.css").is_file());
    assert!(out_dir.join("ProductList.bindings.json").is_file());
    assert!(out_dir.join("ProductList.patch.json").is_file());
    assert!(out_dir.join("ProductList.patchc.json").is_file());
    assert!(out_dir.join("report.json").is_file());
    assert!(!out_dir.join("ProductList.wasm").exists());
    assert!(!out_dir.join("ProductList.wexload.json").exists());
    assert!(!out_dir.join("ProductList.runtime.json").exists());
    assert!(!out_dir.join("ProductList.runtimec.json").exists());
    assert!(!out_dir.join("ProductList.host.js").exists());

    let report = fs::read_to_string(out_dir.join("report.json")).expect("report");
    assert!(report.contains(r#""wasm":"""#));
    assert!(report.contains(r#""browser_host_adapter":"""#));
    assert!(report.contains(r#""requires_wasm":false"#));
    assert!(report.contains(r#""js_bytes":0"#));
    assert!(report.contains(r#""wasm_bytes":0"#));
    assert!(report.contains(r#""wasm_lazy_trigger_events":[]"#));
    assert!(report.contains(r#""wasm_readiness_contract":"not_required""#));

    let sitemap = fs::read_to_string(out_dir.join("sitemap-index.xml")).expect("sitemap");
    assert!(sitemap.contains(r#"<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">"#));
    assert!(!sitemap.contains("<loc>"));
    assert!(!sitemap.contains("wex.local"));

    let verify = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("verify")
        .arg("--strict")
        .arg(&out_dir)
        .output()
        .expect("run wexc verify");
    assert!(
        verify.status.success(),
        "{}",
        String::from_utf8_lossy(&verify.stderr)
    );

    let benchmark_path = out_dir.join("benchmark-run.json");
    let benchmark = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("benchmark-run")
        .arg("--out")
        .arg(&benchmark_path)
        .arg("--max-js-bytes")
        .arg("0")
        .arg("--max-host-adapter-js-bytes")
        .arg("0")
        .arg("--max-deferred-interactivity-bytes")
        .arg("0")
        .arg(&out_dir)
        .output()
        .expect("run wexc benchmark-run");
    assert!(
        benchmark.status.success(),
        "{}",
        String::from_utf8_lossy(&benchmark.stderr)
    );

    let benchmark = fs::read_to_string(benchmark_path).expect("benchmark");
    assert!(benchmark.contains(r#""wasm_bytes":0"#));
    assert!(benchmark.contains(r#""host_adapter_js_bytes":0"#));
    assert!(benchmark.contains(r#""deferred_interactivity_transfer_bytes":0"#));
    assert!(benchmark.contains(r#""zero_js_core":true"#));
}

#[test]
// Quality-lint function: build_command_rejects_invalid_fixture_without_report.
fn build_command_rejects_invalid_fixture_without_report() {
    let fixture = fixture("dangerous-href.wex");
    let out_dir = temp_dir("wexc-build-dangerous-href");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("WEX0402_DANGEROUS_URL"));
    assert!(!out_dir.join("report.json").exists());
}

#[test]
// Quality-lint function: build_command_resolves_local_imported_types.
fn build_command_resolves_local_imported_types() {
    let fixture = fixture("ImportedProductCard.wex");
    let out_dir = temp_dir("wexc-build-imported-product-card");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("ImportedProductCard.html").is_file());
    assert!(out_dir.join("ImportedProductCard.wasm").is_file());
}

#[test]
// Quality-lint function: build_command_selects_named_component.
fn build_command_selects_named_component() {
    let fixture = fixture("MultiComponent.wex");
    let out_dir = temp_dir("wexc-build-selected-component");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--component")
        .arg("MiniCard")
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("MiniCard.html").is_file());
    assert!(out_dir.join("MiniCard.wasm").is_file());
    assert!(!out_dir.join("ProductCard.html").exists());
}

#[test]
// Quality-lint function: build_command_rejects_missing_import.
fn build_command_rejects_missing_import() {
    let fixture = fixture("MissingImport.wex");
    let out_dir = temp_dir("wexc-build-missing-import");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("WEX0001_FILE_NOT_FOUND"));
}

#[test]
// Quality-lint function: build_command_rejects_missing_component_selection.
fn build_command_rejects_missing_component_selection() {
    let fixture = fixture("MultiComponent.wex");
    let out_dir = temp_dir("wexc-build-missing-component");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--component")
        .arg("Missing")
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("component `Missing` not found"));
}

#[test]
// Quality-lint function: build_command_accepts_generous_initial_transfer_budget.
fn build_command_accepts_generous_initial_transfer_budget() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-build-budget-pass");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--max-initial-bytes")
        .arg("100000")
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("report.json").is_file());
}

#[test]
// Quality-lint function: build_command_accepts_generous_performance_budgets.
fn build_command_accepts_generous_performance_budgets() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-build-perf-budgets-pass");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--max-critical-css-bytes")
        .arg("100000")
        .arg("--max-wasm-bytes")
        .arg("100000")
        .arg("--max-host-boundary-calls")
        .arg("1")
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("report.json").is_file());
}

#[test]
// Quality-lint function: build_command_rejects_wasm_budget_violation_without_report.
fn build_command_rejects_wasm_budget_violation_without_report() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-build-wasm-budget-fail");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--max-wasm-bytes")
        .arg("1")
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("Wasm size budget"));
    assert_no_partial_product_card_outputs(&out_dir);
}

#[test]
// Quality-lint function: build_command_rejects_host_boundary_budget_violation_without_report.
fn build_command_rejects_host_boundary_budget_violation_without_report() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-build-host-boundary-budget-fail");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--max-host-boundary-calls")
        .arg("0")
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("host boundary call budget"));
    assert_no_partial_product_card_outputs(&out_dir);
}

#[test]
// Quality-lint function: build_command_rejects_initial_transfer_budget_violation_without_report.
fn build_command_rejects_initial_transfer_budget_violation_without_report() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-build-budget-fail");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--max-initial-bytes")
        .arg("1")
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("initial transfer budget"));
    assert_no_partial_product_card_outputs(&out_dir);
}

// Quality-lint function: assert_no_partial_product_card_outputs.
fn assert_no_partial_product_card_outputs(out_dir: &std::path::Path) {
    assert!(!out_dir.join("report.json").exists());
    assert!(!out_dir.join("ProductCard.wasm").exists());
    assert!(!out_dir.join(".wex-artifact-staging").exists());
}

#[test]
// Quality-lint function: build_command_rejects_invalid_initial_transfer_budget_value.
fn build_command_rejects_invalid_initial_transfer_budget_value() {
    let fixture = fixture("ProductCard.wex");
    let out_dir = temp_dir("wexc-build-budget-invalid");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg("--max-initial-bytes")
        .arg("big")
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("Invalid --max-initial-bytes value"));
}

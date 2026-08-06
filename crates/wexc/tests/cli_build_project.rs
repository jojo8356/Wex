#[path = "support/fixtures.rs"]
mod fixtures;
#[path = "support/temp_dir.rs"]
mod temp_dir_support;
#[path = "support/temp_project_config.rs"]
mod temp_project_config_support;

use std::{fs, process::Command};

use fixtures::fixture;
use temp_dir_support::temp_dir;
use temp_project_config_support::temp_project_config;

#[test]
// Quality-lint function: build_project_config_writes_multiple_complete_route_pages.
fn build_project_config_writes_multiple_complete_route_pages() {
    let config = temp_project_config(
        "wexc-build-project-multi-route-config",
        &format!(
            r#"{{
  "site": "https://example.com",
  "routes": [
    {{ "path": "/", "source": "{}" }},
    {{ "path": "/products/card", "source": "{}" }}
  ]
}}"#,
            fixture("ProductList.wex").display(),
            fixture("ProductCard.wex").display()
        ),
    );
    let out_dir = temp_dir("wexc-build-project-multi-route");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("index.html").is_file());
    assert!(out_dir.join("products/card/index.html").is_file());
    assert!(out_dir.join("sitemap-index.xml").is_file());
    assert!(out_dir.join("project-report.json").is_file());
    assert!(out_dir.join("reports/index.report.json").is_file());
    assert!(out_dir.join("reports/products/card.report.json").is_file());
    assert!(out_dir.join("assets/index.css").is_file());
    assert!(out_dir.join("assets/products/card.css").is_file());
    assert!(out_dir.join("artifacts/index.bindings.json").is_file());
    assert!(out_dir
        .join("artifacts/products/card.bindings.json")
        .is_file());
    assert!(!out_dir.join(".wex-wasm-build").exists());

    let home = fs::read_to_string(out_dir.join("index.html")).expect("home");
    assert!(home.starts_with("<!doctype html>"));
    assert!(home.contains(r#"<link rel="canonical" href="https://example.com/">"#));
    let product = fs::read_to_string(out_dir.join("products/card/index.html")).expect("product");
    assert!(product.starts_with("<!doctype html>"));
    assert!(
        product.contains(r#"<link rel="canonical" href="https://wex.dev/products/product-card">"#)
    );

    let sitemap = fs::read_to_string(out_dir.join("sitemap-index.xml")).expect("sitemap");
    assert!(sitemap.contains("<loc>https://example.com/</loc>"));
    assert!(sitemap.contains("<loc>https://wex.dev/products/product-card</loc>"));

    let project_report =
        fs::read_to_string(out_dir.join("project-report.json")).expect("project report");
    assert!(project_report.contains(r#""schema_version":"wex.project-report.v1""#));
    assert!(project_report.contains(r#""html":"index.html""#));
    assert!(project_report.contains(r#""html":"products/card/index.html""#));
    assert!(project_report.contains(r#""report":"reports/index.report.json""#));
    assert!(project_report.contains(r#""report":"reports/products/card.report.json""#));
}

#[test]
// Quality-lint function: build_project_namespaces_all_route_artifacts_for_same_component_names.
fn build_project_namespaces_all_route_artifacts_for_same_component_names() {
    let project_dir = temp_dir("wexc-build-project-same-component-sources");
    let a_source = project_dir.join("A.wex");
    let b_source = project_dir.join("B.wex");
    fs::write(
        &a_source,
        r#"client component SameName() {
  view {
    div(class: "a") {
      text("A")
    }
  }
  style scoped {
    a { color: red; }
  }
}
"#,
    )
    .expect("A source");
    fs::write(
        &b_source,
        r#"client component SameName() {
  view {
    div(class: "b") {
      text("B")
    }
  }
  style scoped {
    b { color: blue; }
  }
}
"#,
    )
    .expect("B source");
    let config = project_dir.join("wex-project.json");
    fs::write(
        &config,
        r#"{
  "site": "https://example.com",
  "routes": [
    { "path": "/a", "source": "A.wex" },
    { "path": "/b", "source": "B.wex" }
  ]
}"#,
    )
    .expect("project config");
    let out_dir = temp_dir("wexc-build-project-same-component-artifacts");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("assets/a.css").is_file());
    assert!(out_dir.join("assets/b.css").is_file());
    assert!(out_dir.join("artifacts/a.bindings.json").is_file());
    assert!(out_dir.join("artifacts/b.bindings.json").is_file());
    assert!(!out_dir.join("SameName.css").exists());

    let a_css = fs::read_to_string(out_dir.join("assets/a.css")).expect("a css");
    let b_css = fs::read_to_string(out_dir.join("assets/b.css")).expect("b css");
    assert!(a_css.contains("color: red"));
    assert!(b_css.contains("color: blue"));

    let a_report = fs::read_to_string(out_dir.join("reports/a.report.json")).expect("a report");
    let b_report = fs::read_to_string(out_dir.join("reports/b.report.json")).expect("b report");
    assert!(a_report.contains(r#""css":"assets/a.css""#));
    assert!(a_report.contains(r#""bindings":"artifacts/a.bindings.json""#));
    assert!(b_report.contains(r#""css":"assets/b.css""#));
    assert!(b_report.contains(r#""bindings":"artifacts/b.bindings.json""#));
}

#[test]
// Quality-lint function: build_project_keeps_route_report_outputs_distinct_for_dash_and_nested_paths.
fn build_project_keeps_route_report_outputs_distinct_for_dash_and_nested_paths() {
    let config = temp_project_config(
        "wexc-build-project-route-report-collision-config",
        &format!(
            r#"{{
  "site": "https://example.com",
  "routes": [
    {{ "path": "/a-b", "source": "{}" }},
    {{ "path": "/a/b", "source": "{}" }}
  ]
}}"#,
            fixture("ProductList.wex").display(),
            fixture("ProductList.wex").display()
        ),
    );
    let out_dir = temp_dir("wexc-build-project-route-report-collision");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("a-b/index.html").is_file());
    assert!(out_dir.join("a/b/index.html").is_file());
    assert!(out_dir.join("reports/a-b.report.json").is_file());
    assert!(out_dir.join("reports/a/b.report.json").is_file());

    let dash_report =
        fs::read_to_string(out_dir.join("reports/a-b.report.json")).expect("dash route report");
    let nested_report =
        fs::read_to_string(out_dir.join("reports/a/b.report.json")).expect("nested route report");
    assert!(dash_report.contains(r#""html":"a-b/index.html""#));
    assert!(dash_report.contains(r#""canonical":"https://example.com/a-b""#));
    assert!(nested_report.contains(r#""html":"a/b/index.html""#));
    assert!(nested_report.contains(r#""canonical":"https://example.com/a/b""#));

    let project_report =
        fs::read_to_string(out_dir.join("project-report.json")).expect("project report");
    assert!(project_report.contains(r#""path":"/a-b""#));
    assert!(project_report.contains(r#""report":"reports/a-b.report.json""#));
    assert!(project_report.contains(r#""path":"/a/b""#));
    assert!(project_report.contains(r#""report":"reports/a/b.report.json""#));
}

#[test]
// Quality-lint function: build_project_rejects_duplicate_route_outputs_before_publish.
fn build_project_rejects_duplicate_route_outputs_before_publish() {
    let config = temp_project_config(
        "wexc-build-project-duplicate-route-output-config",
        &format!(
            r#"{{
  "site": "https://example.com",
  "routes": [
    {{ "path": "/a-b", "source": "{}" }},
    {{ "path": "/a*b", "source": "{}" }}
  ]
}}"#,
            fixture("ProductList.wex").display(),
            fixture("ProductList.wex").display()
        ),
    );
    let out_dir = temp_dir("wexc-build-project-duplicate-route-output");
    fs::write(out_dir.join("existing.txt"), "keep").expect("existing dist marker");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("duplicate route output"));
    assert!(stderr.contains("assets/a-b.css"));
    assert_eq!(
        fs::read_to_string(out_dir.join("existing.txt")).expect("existing dist marker"),
        "keep"
    );
    assert!(!out_dir.join("project-report.json").exists());
    assert!(!out_dir.join("reports").exists());
}

#[test]
// Quality-lint function: build_project_rejects_root_current_dir_route_before_publish.
fn build_project_rejects_root_current_dir_route_before_publish() {
    let config = temp_project_config(
        "wexc-build-project-root-current-dir-config",
        &format!(
            r#"{{
  "site": "https://example.com",
  "routes": [
    {{ "path": "/", "source": "{}" }},
    {{ "path": "/.", "source": "{}" }}
  ]
}}"#,
            fixture("ProductList.wex").display(),
            fixture("ProductList.wex").display()
        ),
    );
    let out_dir = temp_dir("wexc-build-project-root-current-dir");
    fs::write(out_dir.join("existing.txt"), "keep").expect("existing dist marker");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Current-directory segments are not allowed"));
    assert_no_project_publication(&out_dir);
}

#[test]
// Quality-lint function: build_project_rejects_nested_current_dir_route_before_publish.
fn build_project_rejects_nested_current_dir_route_before_publish() {
    let config = temp_project_config(
        "wexc-build-project-nested-current-dir-config",
        &format!(
            r#"{{
  "site": "https://example.com",
  "routes": [
    {{ "path": "/a", "source": "{}" }},
    {{ "path": "/a/.", "source": "{}" }}
  ]
}}"#,
            fixture("ProductList.wex").display(),
            fixture("ProductList.wex").display()
        ),
    );
    let out_dir = temp_dir("wexc-build-project-nested-current-dir");
    fs::write(out_dir.join("existing.txt"), "keep").expect("existing dist marker");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Current-directory segments are not allowed"));
    assert_no_project_publication(&out_dir);
}

#[test]
// Quality-lint function: build_project_rejects_duplicate_canonical_routes.
fn build_project_rejects_duplicate_canonical_routes() {
    let config = temp_project_config(
        "wexc-build-project-duplicate-canonical-config",
        &format!(
            r#"{{
  "site": "https://example.com",
  "routes": [
    {{ "path": "/a", "source": "{}" }},
    {{ "path": "/b", "source": "{}" }}
  ]
}}"#,
            fixture("ProductCard.wex").display(),
            fixture("ProductCard.wex").display()
        ),
    );
    let out_dir = temp_dir("wexc-build-project-duplicate-canonical");
    fs::write(out_dir.join("existing.txt"), "keep").expect("existing dist marker");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("duplicate canonical"));
    assert!(stderr.contains("https://wex.dev/products/product-card"));
    assert_no_partial_project_dist(&out_dir);
}

// Quality-lint function: assert_no_project_publication.
fn assert_no_project_publication(out_dir: &std::path::Path) {
    assert_eq!(
        fs::read_to_string(out_dir.join("existing.txt")).expect("existing dist marker"),
        "keep"
    );
    assert!(!out_dir.join("project-report.json").exists());
    assert!(!out_dir.join("reports").exists());
    assert!(!out_dir.join("index.html").exists());
}

#[test]
// Quality-lint function: build_project_file_system_routing_discovers_nested_index_and_groups.
fn build_project_file_system_routing_discovers_nested_index_and_groups() {
    let project_dir = temp_dir("wexc-build-project-file-routes-config");
    let routes_dir = project_dir.join("routes");
    fs::create_dir_all(routes_dir.join("products")).expect("products routes");
    fs::create_dir_all(routes_dir.join("(marketing)")).expect("marketing group");
    fs::copy(fixture("ProductList.wex"), routes_dir.join("index.wex")).expect("copy index route");
    fs::copy(
        fixture("ProductCard.wex"),
        routes_dir.join("products/card.wex"),
    )
    .expect("copy product route");
    fs::copy(
        fixture("ProductList.wex"),
        routes_dir.join("(marketing)/about.wex"),
    )
    .expect("copy grouped route");
    let config = project_dir.join("wex-project.json");
    fs::write(
        &config,
        r#"{
  "site": "https://example.com",
  "routing": {
    "mode": "file-system",
    "convention": "solidstart",
    "routesDir": "routes",
    "routeExtensions": ["wex"],
    "indexNames": ["index", "_index"]
  }
}"#,
    )
    .expect("project config");

    let out_dir = temp_dir("wexc-build-project-file-routes");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("index.html").is_file());
    assert!(out_dir.join("products/card/index.html").is_file());
    assert!(out_dir.join("about/index.html").is_file());

    let project_report =
        fs::read_to_string(out_dir.join("project-report.json")).expect("project report");
    assert!(
        project_report.contains(r#""routing":{"mode":"file-system","convention":"solidstart"}"#)
    );
    assert!(project_report.contains(r#""path":"/""#));
    assert!(project_report.contains(r#""path":"/about""#));
    assert!(project_report.contains(r#""path":"/products/card""#));

    let sitemap = fs::read_to_string(out_dir.join("sitemap-index.xml")).expect("sitemap");
    assert!(sitemap.contains("<loc>https://example.com/</loc>"));
    assert!(sitemap.contains("<loc>https://example.com/about</loc>"));
    assert!(sitemap.contains("<loc>https://wex.dev/products/product-card</loc>"));
}

#[test]
// Quality-lint function: build_project_file_system_routing_rejects_dynamic_routes_without_prerender_params.
fn build_project_file_system_routing_rejects_dynamic_routes_without_prerender_params() {
    let project_dir = temp_dir("wexc-build-project-dynamic-file-route-config");
    let routes_dir = project_dir.join("routes/blog");
    fs::create_dir_all(&routes_dir).expect("blog routes");
    fs::copy(fixture("ProductList.wex"), routes_dir.join("[slug].wex"))
        .expect("copy dynamic route");
    let config = project_dir.join("wex-project.json");
    fs::write(
        &config,
        r#"{
  "site": "https://example.com",
  "routing": {
    "mode": "file-system",
    "convention": "next",
    "routesDir": "routes"
  }
}"#,
    )
    .expect("project config");

    let out_dir = temp_dir("wexc-build-project-dynamic-file-route");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(!output.status.success());
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(stderr.contains("Dynamic file route segment"));
    assert!(stderr.contains("requires prerender params"));
    assert!(!out_dir.join("project-report.json").exists());
}

// Quality-lint function: assert_no_partial_project_dist.
fn assert_no_partial_project_dist(out_dir: &std::path::Path) {
    let mut entries = fs::read_dir(out_dir)
        .expect("read project dist")
        .map(|entry| entry.expect("project dist entry").file_name())
        .map(|name| name.to_string_lossy().into_owned())
        .collect::<Vec<_>>();
    entries.sort();
    assert_eq!(entries, vec!["existing.txt"]);
    assert_eq!(
        fs::read_to_string(out_dir.join("existing.txt")).expect("existing dist marker"),
        "keep"
    );
    let parent = out_dir.parent().expect("out dir parent");
    let staging_prefix = ".wex-project-staging-";
    let backup_fragment = ".wex-project-backup-";
    for entry in fs::read_dir(parent).expect("read out dir parent") {
        let entry = entry.expect("parent entry");
        let name = entry.file_name();
        let name = name.to_string_lossy();
        assert!(
            !name.starts_with(staging_prefix),
            "stale project staging dir: {name}"
        );
        assert!(
            !name.contains(backup_fragment),
            "stale project backup dir: {name}"
        );
    }
}

#[test]
// Quality-lint function: build_project_next_convention_maps_page_files_to_parent_routes.
fn build_project_next_convention_maps_page_files_to_parent_routes() {
    let project_dir = temp_dir("wexc-build-project-next-file-routes-config");
    let routes_dir = project_dir.join("routes");
    fs::create_dir_all(routes_dir.join("shop")).expect("shop routes");
    fs::copy(fixture("ProductList.wex"), routes_dir.join("page.wex")).expect("copy root page");
    fs::copy(fixture("ProductList.wex"), routes_dir.join("shop/page.wex")).expect("copy shop page");
    let config = project_dir.join("wex-project.json");
    fs::write(
        &config,
        r#"{
  "site": "https://example.com",
  "routing": {
    "mode": "file-system",
    "convention": "next",
    "routesDir": "routes"
  }
}"#,
    )
    .expect("project config");

    let out_dir = temp_dir("wexc-build-project-next-file-routes");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("index.html").is_file());
    assert!(out_dir.join("shop/index.html").is_file());

    let project_report =
        fs::read_to_string(out_dir.join("project-report.json")).expect("project report");
    assert!(project_report.contains(r#""routing":{"mode":"file-system","convention":"next"}"#));
    assert!(project_report.contains(r#""path":"/""#));
    assert!(project_report.contains(r#""path":"/shop""#));
}

#[path = "support/fixtures.rs"]
mod fixtures;
#[path = "support/temp_dir.rs"]
mod temp_dir_support;
#[path = "support/temp_source.rs"]
mod temp_source_support;

use std::process::Command;

use fixtures::fixture;
use temp_source_support::temp_source;

#[test]
// Quality-lint function: tree_command_emits_style_free_component_architecture.
fn tree_command_emits_style_free_component_architecture() {
    let fixture = fixture("WexBoard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("tree")
        .arg(&fixture)
        .output()
        .expect("run wexc tree");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains("component WexBoard"));
    assert!(stdout.contains("- section id=\"board\" aria-label=\"WexBoard demo\""));
    assert!(stdout.contains("- section aria-label=\"Backlog\""));
    assert!(stdout.contains("- for card in cards key card.id"));
    assert!(stdout.contains("- h3"));
    assert!(stdout.contains("- text({card.title})"));
    assert!(stdout.contains("onClick=handler"));
    assert!(!stdout.contains("boardShell"));
    assert!(!stdout.contains("taskCard"));
    assert!(!stdout.contains("style scoped"));
    assert!(!stdout.contains("display:"));
}

#[test]
// Quality-lint function: three_alias_emits_same_tree_command.
fn three_alias_emits_same_tree_command() {
    let fixture = fixture("WexBoard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("three")
        .arg("--component")
        .arg("WexBoard")
        .arg(&fixture)
        .output()
        .expect("run wexc three");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.starts_with("component WexBoard\n"));
}

#[test]
// Quality-lint function: inspect_command_emits_name_graph_json.
fn inspect_command_emits_name_graph_json() {
    let fixture = fixture("ProductCard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("name-graph")
        .arg(&fixture)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains(r#""components":[{"name":"ProductCard""#));
    assert!(stdout.contains(r#""handlers":[{"name":"onClick","type_name":"Handler"}]"#));
}

#[test]
// Quality-lint function: inspect_command_emits_schema_graph_json.
fn inspect_command_emits_schema_graph_json() {
    let source = temp_source(
        "schema-inspect",
        r#"type ProductId = String @pattern("prod_[0-9]+")
// Quality-lint type: Product.
type Product = { id: ProductId name: String description: Option<String> }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("schemas")
        .arg(&source)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("schema json");
    assert_eq!(json["schema_version"], "wex.schemas.v1");
    assert!(json["source"]
        .as_str()
        .expect("source")
        .ends_with("input.wex"));
    let schemas = json["schemas"].as_array().expect("schemas");
    assert!(schemas.iter().any(|schema| schema["name"] == "ProductId"
        && schema["kind"] == "alias"
        && schema["checks"][0]["name"] == "pattern"));
    assert!(schemas.iter().any(|schema| schema["name"] == "Product"
        && schema["kind"] == "object"
        && schema["strict"] == true));
}

#[test]
// Quality-lint function: inspect_command_emits_schema_boundary_json.
fn inspect_command_emits_schema_boundary_json() {
    let source = temp_source(
        "schema-boundary-inspect",
        r#"type ProductId = String @pattern("prod_[0-9]+")
// Quality-lint type: Product.
type Product = { id: ProductId name: String description: Option<String> }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("schema-boundary")
        .arg(&source)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    let json: serde_json::Value = serde_json::from_str(&stdout).expect("schema boundary json");
    assert_eq!(json["schema_version"], "wex.schema-boundary.v1");
    assert_eq!(json["runtime_owner"], "rust_wasm");
    assert_eq!(json["js_validation_core"], false);
    assert_eq!(json["wasm_required_by_default"], false);
    assert!(json["schemas"]
        .as_array()
        .expect("schemas")
        .iter()
        .any(|schema| schema["name"] == "ProductId"
            && schema["kind"] == "alias"
            && schema["checks"][0]["runtime_owner"] == "rust_wasm"));
}

#[test]
// Quality-lint function: inspect_command_emits_tokens_json.
fn inspect_command_emits_tokens_json() {
    let fixture = fixture("ProductCard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("tokens")
        .arg(&fixture)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains(r#""tokens":[{"kind":"keyword_type""#));
    assert!(stdout.contains(r#""lexeme":"Product""#));
    assert!(!stdout.contains("Token {"));
}

#[test]
// Quality-lint function: inspect_command_emits_hir_json.
fn inspect_command_emits_hir_json() {
    let fixture = fixture("ProductCard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("hir")
        .arg(&fixture)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains(r#""components":[{"name":"ProductCard""#));
    assert!(stdout.contains(r#""view":{"kind":"fragment""#));
    assert!(stdout.contains(r#""kind":"element","tag":"article""#));
    assert!(!stdout.contains("HirProgram"));
}

#[test]
// Quality-lint function: inspect_command_emits_ast_json.
fn inspect_command_emits_ast_json() {
    let fixture = fixture("ProductCard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("ast")
        .arg(&fixture)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains(r#""items":[{"kind":"type","name":"Product""#));
    assert!(stdout.contains(r#""kind":"client_component","name":"ProductCard""#));
    assert!(stdout.contains(r#""view_nodes":[{"kind":"element","tag":"article""#));
    assert!(!stdout.contains("Program {"));
}

#[test]
// Quality-lint function: inspect_command_emits_typed_ir_json.
fn inspect_command_emits_typed_ir_json() {
    let fixture = fixture("ProductCard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("typed-ir")
        .arg(&fixture)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains(r#""name":"ProductCard""#));
    assert!(stdout.contains(r#""event_name":"onClick""#));
    assert!(stdout.contains(r#""effect":"storage""#));
}

#[test]
// Quality-lint function: inspect_command_selects_component_for_plan_outputs.
fn inspect_command_selects_component_for_plan_outputs() {
    let fixture = fixture("MultiComponent.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("patch-plan")
        .arg("--component")
        .arg("MiniCard")
        .arg(&fixture)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains(r#""component_name":"MiniCard""#));
    assert!(!stdout.contains(r#""component_name":"ProductCard""#));
}

#[test]
// Quality-lint function: inspect_command_emits_wex_mir_json.
fn inspect_command_emits_wex_mir_json() {
    let fixture = fixture("ProductCard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("wex-mir")
        .arg(&fixture)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains(r#""component_name":"ProductCard""#));
    assert!(stdout.contains(r#""blocks":["#));
    assert!(stdout.contains(r#""terminator":"return_to_host""#));
    assert!(!stdout.contains("WexMirComponent"));
}

#[test]
// Quality-lint function: inspect_command_emits_keyed_list_patch_plan_without_wasm_handlers.
fn inspect_command_emits_keyed_list_patch_plan_without_wasm_handlers() {
    let fixture = fixture("ProductList.wex");
    for (emit, required_marker) in [
        ("wex-mir", r#""patch_binding":"dom.apply_keyed_list_patch""#),
        ("patch-plan", r#""diff_strategy":"stable_keyed_dom_patch""#),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
            .arg("inspect")
            .arg("--emit")
            .arg(emit)
            .arg(&fixture)
            .output()
            .expect("run wexc inspect");

        assert!(
            output.status.success(),
            "{emit}: {}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
        assert!(stdout.contains(r#""component_name":"ProductList""#));
        assert!(stdout.contains(r#""keyed_lists":[{"#), "{emit}: {stdout}");
        assert!(
            stdout.contains(r#""key_type":"ProductId""#),
            "{emit}: {stdout}"
        );
        assert!(stdout.contains(required_marker), "{emit}: {stdout}");
    }
}

#[test]
// Quality-lint function: inspect_command_emits_render_ir_json.
fn inspect_command_emits_render_ir_json() {
    let fixture = fixture("ProductCard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("render-ir")
        .arg(&fixture)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains(r#""components":[{"name":"ProductCard""#));
    assert!(stdout.contains(r#""kind":"element""#));
    assert!(stdout.contains(r#""staticness":"interactive""#));
    assert!(!stdout.contains("RenderProgram"));
}

#[test]
// Quality-lint function: inspect_command_emits_output_plan_json.
fn inspect_command_emits_output_plan_json() {
    let fixture = fixture("ProductCard.wex");
    for (emit, required_marker, debug_marker) in [
        ("html-plan", r#""hydration":"runtime_boundary""#, "HtmlPlan"),
        ("css-plan", r#""selector":".productCard""#, "CssPlan"),
        (
            "wasm-plan",
            r#""crate_name":"productcard_runtime""#,
            "WasmPlan",
        ),
        (
            "runtime-adapter",
            r#""strategy":"rust_wasm_host_adapter""#,
            "RuntimeAdapterPlan",
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
            .arg("inspect")
            .arg("--emit")
            .arg(emit)
            .arg(&fixture)
            .output()
            .expect("run wexc inspect");

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
        assert!(stdout.contains(r#""component_name":"ProductCard""#));
        assert!(stdout.contains(required_marker), "{emit}: {stdout}");
        assert!(!stdout.contains(debug_marker), "{emit}: {stdout}");
    }
}

#[test]
// Quality-lint function: inspect_command_emits_browser_host_adapter.
fn inspect_command_emits_browser_host_adapter() {
    let fixture = fixture("ProductCard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("inspect")
        .arg("--emit")
        .arg("browser-host-adapter")
        .arg(&fixture)
        .output()
        .expect("run wexc inspect");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains("@wex-browser-host-adapter"));
    assert!(stdout.contains("schema_version: wex.browser-host-adapter.v1"));
    assert!(stdout.contains(r#"component_name: "ProductCard""#));
    assert!(stdout.contains("globalThis.__WEX_BROWSER_HOST_ADAPTER__"));
}

#[test]
// Quality-lint function: inspect_command_matches_compact_golden_snapshots.
fn inspect_command_matches_compact_golden_snapshots() {
    let fixture = fixture("ProductCard.wex");
    for (emit, snapshot) in [
        (
            "typed-ir",
            include_str!("snapshots/inspect-productcard.typed-ir.json"),
        ),
        (
            "wex-mir",
            include_str!("snapshots/inspect-productcard.wex-mir.json"),
        ),
        (
            "patch-plan",
            include_str!("snapshots/inspect-productcard.patch-plan.json"),
        ),
        (
            "wasm-plan",
            include_str!("snapshots/inspect-productcard.wasm-plan.json"),
        ),
    ] {
        let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
            .arg("inspect")
            .arg("--emit")
            .arg(emit)
            .arg(&fixture)
            .output()
            .expect("run wexc inspect");

        assert!(
            output.status.success(),
            "{}",
            String::from_utf8_lossy(&output.stderr)
        );
        let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
        assert_eq!(stdout.trim_end(), snapshot.trim_end(), "{emit} snapshot");
    }
}

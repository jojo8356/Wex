use wex_compiler::{
    build_name_graph, emit_schema_boundary_plan_json, lower_program_to_hir, parse_source,
    plan_schema_boundary, SourceFile, SCHEMA_BOUNDARY_VERSION,
};

// Test scenario: schema_boundary_json_declares_rust_wasm_as_validation_owner.
#[test]
// Test helper: schema_boundary_json_declares_rust_wasm_as_validation_owner.
fn schema_boundary_json_declares_rust_wasm_as_validation_owner() {
    let source = SourceFile::new(
        "schema-boundary.wex",
        r#"type ProductId = String @pattern("prod_[0-9]+")
type ProductName = String @minLength(3) @maxLength(12)
type Stock = Int @min(0) @max(99)
type Featured = Bool @literal(true)
type Product = { id: ProductId name: ProductName stock: Stock featured: Featured description: Option<String> }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );

    let program = parse_source(&source).expect("parse");
    let hir = lower_program_to_hir(&program);
    let graph = build_name_graph(&hir);
    let plan = plan_schema_boundary(&graph);
    let json = emit_schema_boundary_plan_json(&plan);
    let value: serde_json::Value = serde_json::from_str(&json).expect("schema boundary json");

    assert_eq!(value["schema_version"], SCHEMA_BOUNDARY_VERSION);
    assert_eq!(value["runtime_owner"], "rust_wasm");
    assert_eq!(value["compile_time_fixture_validation"], true);
    assert_eq!(value["js_validation_core"], false);
    assert_eq!(value["wasm_required_by_default"], false);
    assert_eq!(value["activation"], "explicit_runtime_boundary_only");

    let contract = value["diagnostic_contract"]
        .as_array()
        .expect("diagnostic contract");
    assert!(contract.iter().any(|item| item == "stable_schema_ids"));
    assert!(contract.iter().any(|item| item == "stable_check_ids"));
    assert!(contract.iter().any(|item| item == "schema_paths"));
    assert!(contract.iter().any(|item| item == "structured_issues"));

    let schemas = value["schemas"].as_array().expect("schemas");
    let product_id = schemas
        .iter()
        .find(|schema| schema["name"] == "ProductId")
        .expect("ProductId schema");
    assert_eq!(product_id["id"], 0);
    assert_eq!(product_id["kind"], "alias");
    assert_eq!(product_id["runtime_owner"], "rust_wasm");
    assert_eq!(product_id["checks"][0]["id"], 0);
    assert_eq!(product_id["checks"][0]["name"], "pattern");
    assert_eq!(product_id["checks"][0]["runtime_owner"], "rust_wasm");
    assert_eq!(product_id["checks"][0]["args"][0]["kind"], "string");

    let product_name = schemas
        .iter()
        .find(|schema| schema["name"] == "ProductName")
        .expect("ProductName schema");
    assert_eq!(product_name["checks"][0]["id"], 1);
    assert_eq!(product_name["checks"][1]["id"], 2);

    let product = schemas
        .iter()
        .find(|schema| schema["name"] == "Product")
        .expect("Product schema");
    assert_eq!(product["kind"], "object");
    assert_eq!(product["runtime_owner"], "rust_wasm");
    assert_eq!(product["strict"], true);
    let fields = product["fields"].as_array().expect("fields");
    assert!(fields
        .iter()
        .any(|field| field["name"] == "description" && field["required"] == false));
}

use wex_compiler::{
    build_name_graph, emit_schema_graph_json, lower_program_to_hir, parse_source, SourceFile,
    SCHEMA_GRAPH_VERSION,
};

// Test scenario: schema_graph_json_lists_objects_aliases_checks_and_spans.
#[test]
// Test helper: schema_graph_json_lists_objects_aliases_checks_and_spans.
fn schema_graph_json_lists_objects_aliases_checks_and_spans() {
    let source = SourceFile::new(
        "schemas.wex",
        r#"type ProductId = String @pattern("prod_[0-9]+")
type ProductName = String @minLength(3) @maxLength(12)
type Stock = Int @min(0) @max(99)
type Visibility = String @oneOf("public", "private")
type Featured = Bool @literal(true)
type Product = { id: ProductId name: ProductName stock: Stock visibility: Visibility featured: Featured description: Option<String> }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let hir = lower_program_to_hir(&program);
    let graph = build_name_graph(&hir);
    let json = emit_schema_graph_json(&graph, source.path());
    let value: serde_json::Value = serde_json::from_str(&json).expect("schema json");

    assert_eq!(value["schema_version"], SCHEMA_GRAPH_VERSION);
    assert_eq!(value["source"], "schemas.wex");

    let schemas = value["schemas"].as_array().expect("schemas");
    let product_id = schemas
        .iter()
        .find(|schema| schema["name"] == "ProductId")
        .expect("ProductId schema");
    assert_eq!(product_id["kind"], "alias");
    assert_eq!(product_id["base_type"], "String");
    assert!(product_id["span"]["start"].is_u64());
    assert_eq!(product_id["checks"][0]["name"], "pattern");
    assert_eq!(product_id["checks"][0]["args"][0]["kind"], "string");
    assert_eq!(product_id["checks"][0]["args"][0]["value"], "prod_[0-9]+");

    let product_name = schemas
        .iter()
        .find(|schema| schema["name"] == "ProductName")
        .expect("ProductName schema");
    assert_eq!(product_name["checks"][0]["name"], "minLength");
    assert_eq!(product_name["checks"][0]["args"][0]["kind"], "int");
    assert_eq!(product_name["checks"][1]["name"], "maxLength");

    let stock = schemas
        .iter()
        .find(|schema| schema["name"] == "Stock")
        .expect("Stock schema");
    assert_eq!(stock["checks"][0]["name"], "min");
    assert_eq!(stock["checks"][1]["name"], "max");

    let visibility = schemas
        .iter()
        .find(|schema| schema["name"] == "Visibility")
        .expect("Visibility schema");
    assert_eq!(visibility["checks"][0]["name"], "oneOf");
    assert_eq!(visibility["checks"][0]["args"][0]["kind"], "string");
    assert_eq!(visibility["checks"][0]["args"][1]["value"], "private");

    let featured = schemas
        .iter()
        .find(|schema| schema["name"] == "Featured")
        .expect("Featured schema");
    assert_eq!(featured["checks"][0]["name"], "literal");
    assert_eq!(featured["checks"][0]["args"][0]["kind"], "bool");
    assert_eq!(featured["checks"][0]["args"][0]["value"], true);

    let product = schemas
        .iter()
        .find(|schema| schema["name"] == "Product")
        .expect("Product schema");
    assert_eq!(product["kind"], "object");
    assert_eq!(product["strict"], true);
    let fields = product["fields"].as_array().expect("fields");
    assert!(fields
        .iter()
        .any(|field| field["name"] == "name" && field["type_name"] == "ProductName"));
    assert!(fields
        .iter()
        .any(|field| field["name"] == "description" && field["required"] == false));
}

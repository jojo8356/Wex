use wex_compiler::{
    build_name_graph, emit_name_graph_json, lower_program_to_hir, parse_source, SourceFile,
};

// Test scenario: product_card_name_graph_lists_core_symbols.
#[test]
// Test helper: product_card_name_graph_lists_core_symbols.
fn product_card_name_graph_lists_core_symbols() {
    let graph = product_card_name_graph();

    assert!(graph.types.iter().any(|entry| entry.name == "Product"));
    assert!(graph
        .components
        .iter()
        .any(|component| component.name == "ProductCard"));
    let component = &graph.components[0];
    assert!(component.params.iter().any(|entry| entry.name == "product"));
    assert!(component
        .handlers
        .iter()
        .any(|entry| entry.name == "onClick"));
    assert!(component
        .scoped_classes
        .iter()
        .any(|entry| entry.name == "productCard"));
}

// Test scenario: name_graph_json_is_machine_readable.
#[test]
// Test helper: name_graph_json_is_machine_readable.
fn name_graph_json_is_machine_readable() {
    let json = emit_name_graph_json(&product_card_name_graph());

    assert!(json.contains(r#""types":[{"name":"Product","shape":"object","fields":["#));
    assert!(json.contains(r#""type_name":"ProductId""#));
    assert!(json.contains(r#""components":[{"name":"ProductCard""#));
    assert!(json.contains(r#""handlers":[{"name":"onClick","type_name":"Handler"}]"#));
    assert!(json.contains(r#""scoped_classes":["#));
}

// Test helper: product_card_name_graph.
fn product_card_name_graph() -> wex_compiler::NameGraph {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let hir = lower_program_to_hir(&program);
    build_name_graph(&hir)
}

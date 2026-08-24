use wex_compiler::{
    check_program, lower_program_to_hir, lower_program_to_render_ir, parse_source, DiagnosticCode,
    HirViewNode, RenderNodeKind, SourceFile,
};

// Test scenario: parses_and_lowers_for_to_hir.
#[test]
// Test helper: parses_and_lowers_for_to_hir.
fn parses_and_lowers_for_to_hir() {
    let program = parse_source(&product_list_source()).expect("parse");
    let hir = lower_program_to_hir(&program);
    let HirViewNode::Fragment(root) = &hir.components[0].view else {
        panic!("root fragment");
    };

    let HirViewNode::For(for_node) = &root.children[0] else {
        panic!("for node");
    };

    assert_eq!(for_node.binding.name, "product");
    assert!(for_node.key.is_some());
    assert_eq!(for_node.body.children.len(), 1);
}

// Test scenario: checker_types_for_binding_from_array_inner_type.
#[test]
// Test helper: checker_types_for_binding_from_array_inner_type.
fn checker_types_for_binding_from_array_inner_type() {
    let program = parse_source(&product_list_source()).expect("parse");
    let checked = check_program(&program).expect("check");

    assert!(checked.components[0]
        .checked_exprs
        .iter()
        .any(|expr| expr.type_name == "String"));
}

// Test scenario: lowerer_emits_repeated_render_node.
#[test]
// Test helper: lowerer_emits_repeated_render_node.
fn lowerer_emits_repeated_render_node() {
    let program = parse_source(&product_list_source()).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let nodes = flatten(&render.components[0].root);

    assert!(nodes
        .iter()
        .any(|node| matches!(node.kind, RenderNodeKind::Repeated)));
    assert!(nodes.iter().any(|node| node.repeat_key.is_some()));
}

// Test scenario: checker_rejects_for_over_non_array.
#[test]
// Test helper: checker_rejects_for_over_non_array.
fn checker_rejects_for_over_non_array() {
    let source = SourceFile::new(
        "BadFor.wex",
        "type Product = { name: String } client component BadFor(product: Product) { view { for item in product { text(item.name) } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("non-array for must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::ExpectedIterable);
}

// Test scenario: checker_rejects_dynamic_for_without_stable_key.
#[test]
// Test helper: checker_rejects_dynamic_for_without_stable_key.
fn checker_rejects_dynamic_for_without_stable_key() {
    let source = SourceFile::new(
        "MissingForKey.wex",
        "type Product = { id: ProductId name: String } client component ProductList(products: Array<Product>) { view { for product in products { article() { text(product.name) } } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("for without stable key must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::MissingStableKey);
}

// Test scenario: render_ir_json_declares_repeated_key.
#[test]
// Test helper: render_ir_json_declares_repeated_key.
fn render_ir_json_declares_repeated_key() {
    let program = parse_source(&product_list_source()).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let json = wex_compiler::emit_render_ir_json(&render);

    assert!(json.contains(r#""kind":"repeated""#));
    assert!(json.contains(r#""repeat_key":{"type_name":"ProductId""#));
    assert!(json.contains(r#""repeat_source":{"iterable":"products""#));
    assert!(json.contains(r#""state_source":"state ProductList products: Array<Product>""#));
    assert!(json.contains(r#""state_type":"Array<Product>""#));
    assert!(json.contains(r#""item_binding":"product""#));
    assert!(json.contains(r#""item_type":"Product""#));
    assert!(json.contains(r#""key_expr":"product.id""#));
    assert!(json.contains(r#""template_html":"<article data-wex-node-id=\""#));
    assert!(json.contains(r#"{{product.name}}"#));
    assert!(json.contains(r#""snapshot_key":"product-42""#));
    assert!(json.contains(r#""snapshot_html":"<article data-wex-node-id=\""#));
    assert!(json.contains("Real Product</article>"));
    assert!(json
        .contains(r#""snapshot_rows":[{"key":"product-42","html":"<article data-wex-node-id=\""#));
    assert!(json.contains(r#""key":"product-43""#));
    assert!(json.contains("Second Product</article>"));
}

// Test helper: product_list_source.
fn product_list_source() -> SourceFile {
    SourceFile::new(
        "ProductList.wex",
        include_str!("../../../fixtures/ProductList.wex"),
    )
}

// Test helper: flatten.
fn flatten(root: &wex_compiler::RenderNode) -> Vec<&wex_compiler::RenderNode> {
    let mut nodes = vec![root];
    for child in &root.children {
        nodes.extend(flatten(child));
    }
    nodes
}

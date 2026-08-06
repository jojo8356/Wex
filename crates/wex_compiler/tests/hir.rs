use wex_compiler::{
    check_hir_program, emit_hir_json, lower_hir_to_render_ir, lower_program_to_hir, parse_source,
    HirFixtureValueKind, HirViewNode, SourceFile,
};

// Test scenario: product_card_hir_separates_types_and_components.
#[test]
// Test helper: product_card_hir_separates_types_and_components.
fn product_card_hir_separates_types_and_components() {
    let hir = product_card_hir();

    assert_eq!(hir.types.len(), 1);
    assert_eq!(hir.types[0].name, "Product");
    assert_eq!(hir.types[0].fields[0].name, "id");
    assert_eq!(hir.types[0].fields[0].type_name, "ProductId");
    assert_eq!(hir.components.len(), 1);
    assert_eq!(hir.components[0].name, "ProductCard");
    assert_eq!(hir.components[0].params.len(), 2);
}

// Test scenario: product_list_hir_preserves_explicit_fixture.
#[test]
// Test helper: product_list_hir_preserves_explicit_fixture.
fn product_list_hir_preserves_explicit_fixture() {
    let hir = product_list_hir();

    assert_eq!(hir.states.len(), 1);
    assert_eq!(hir.states[0].component, "ProductList");
    assert_eq!(hir.states[0].target, "products");
    assert_eq!(hir.states[0].type_name, "Array<Product>");
    assert_eq!(hir.fixtures.len(), 2);
    assert_eq!(hir.fixtures[0].component, "ProductList");
    assert_eq!(hir.fixtures[0].target, "products");
    assert_eq!(hir.fixtures[0].fields[0].name, "id");
    assert_eq!(hir.fixtures[0].fields[0].value, "product-42");
    assert_eq!(hir.fixtures[0].fields[1].name, "name");
    assert_eq!(hir.fixtures[0].fields[1].value, "Real Product");
    assert_eq!(hir.fixtures[1].fields[0].value, "product-43");
    assert_eq!(hir.fixtures[1].fields[1].value, "Second Product");

    let json = emit_hir_json(&hir);
    assert!(json.contains(
        r#""states":[{"component":"ProductList","target":"products","type_name":"Array<Product>"}]"#
    ));
    assert!(json.contains(r#""fixtures":[{"component":"ProductList""#));
    assert!(json.contains(r#""target":"products""#));
    assert!(json.contains(r#""name":"id","value":"product-42""#));
}

// Test scenario: hir_preserves_nested_object_and_array_fixture_values.
#[test]
// Test helper: hir_preserves_nested_object_and_array_fixture_values.
fn hir_preserves_nested_object_and_array_fixture_values() {
    let source = SourceFile::new(
        "NestedFixture.wex",
        r#"fixture ProductCard product { name: "Desk" dimensions: { width: 120 height: 80 } tags: ["desk", "office"] }"#,
    );
    let program = parse_source(&source).expect("parse");
    let hir = lower_program_to_hir(&program);
    let fixture = &hir.fixtures[0];

    assert_eq!(fixture.fields[1].name, "dimensions");
    assert_eq!(fixture.fields[1].value_kind, HirFixtureValueKind::Object);
    assert_eq!(fixture.fields[1].fields[0].name, "width");
    assert_eq!(fixture.fields[1].fields[0].value, "120");
    assert_eq!(fixture.fields[2].name, "tags");
    assert_eq!(fixture.fields[2].value_kind, HirFixtureValueKind::Array);
    assert_eq!(fixture.fields[2].items[0].value, "desk");

    let json = emit_hir_json(&hir);
    assert!(json.contains(r#""value_node":{"kind":"object","fields":["#));
    assert!(json.contains(r#""value_node":{"kind":"array","items":["#));
}

// Test scenario: product_card_hir_normalizes_view_root_to_fragment.
#[test]
// Test helper: product_card_hir_normalizes_view_root_to_fragment.
fn product_card_hir_normalizes_view_root_to_fragment() {
    let hir = product_card_hir();
    let component = &hir.components[0];

    let HirViewNode::Fragment(root) = &component.view else {
        panic!("HIR component view root must be a canonical fragment");
    };

    assert_eq!(root.children.len(), 1);
    assert!(root.span.start < root.span.end);
}

// Test scenario: product_card_hir_collects_handler_facts.
#[test]
// Test helper: product_card_hir_collects_handler_facts.
fn product_card_hir_collects_handler_facts() {
    let hir = product_card_hir();
    let component = &hir.components[0];

    assert_eq!(component.handlers.len(), 1);
    assert_eq!(component.handlers[0].event_name, "onClick");
    assert!(component.handlers[0].span.start < component.handlers[0].span.end);
}

// Test scenario: product_card_hir_preserves_style_scoped.
#[test]
// Test helper: product_card_hir_preserves_style_scoped.
fn product_card_hir_preserves_style_scoped() {
    let hir = product_card_hir();

    assert!(hir.components[0].style_scoped.is_some());
}

// Test scenario: checker_and_render_lowering_accept_hir.
#[test]
// Test helper: checker_and_render_lowering_accept_hir.
fn checker_and_render_lowering_accept_hir() {
    let hir = product_card_hir();
    let checked = check_hir_program(&hir).expect("check hir");
    let render = lower_hir_to_render_ir(&hir, &checked).expect("lower hir");

    assert_eq!(checked.components[0].name, "ProductCard");
    assert_eq!(render.components[0].name, "ProductCard");
    assert_eq!(render.components[0].handlers.len(), 1);
}

// Test scenario: hir_json_is_machine_readable.
#[test]
// Test helper: hir_json_is_machine_readable.
fn hir_json_is_machine_readable() {
    let hir = product_card_hir();
    let json = emit_hir_json(&hir);

    assert!(json.contains(r#""types":[{"name":"Product","shape":"object","fields":["#));
    assert!(json.contains(r#""components":[{"name":"ProductCard""#));
    assert!(json.contains(r#""params":[{"name":"product","type_name":"Product"}"#));
    assert!(json.contains(r#""handlers":[{"event_name":"onClick"}]"#));
    assert!(json.contains(r#""view":{"kind":"fragment""#));
    assert!(json.contains(r#""kind":"element","tag":"article""#));
}

// Test helper: product_card_hir.
fn product_card_hir() -> wex_compiler::HirProgram {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    lower_program_to_hir(&program)
}

// Test helper: product_list_hir.
fn product_list_hir() -> wex_compiler::HirProgram {
    let source = SourceFile::new(
        "ProductList.wex",
        include_str!("../../../fixtures/ProductList.wex"),
    );
    let program = parse_source(&source).expect("parse");
    lower_program_to_hir(&program)
}

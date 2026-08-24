use wex_compiler::{
    build_name_graph, check_hir_program_with_name_graph, check_program, lower_program_to_hir,
    parse_source, DiagnosticCode, SourceFile, DIAGNOSTIC_SCHEMA_VERSION,
};

// Test helper: CLICK_COUNTER_PAGE.
const CLICK_COUNTER_PAGE: &str = "page ClickCounter { state count: Int = 0 view { button(onClick: event => count = count + 1) { text(\"Increment\") } text(count) } }";
// Test helper: CLICK_COUNTER_PLUS_EQUAL_PAGE.
const CLICK_COUNTER_PLUS_EQUAL_PAGE: &str = "page ClickCounter { state count: Int = 0 view { button(onClick: event => count += 1) { text(\"Increment\") } text(count) } }";

// Test scenario: accepts_declared_field_access_with_checked_type_and_span.
#[test]
// Test helper: accepts_declared_field_access_with_checked_type_and_span.
fn accepts_declared_field_access_with_checked_type_and_span() {
    let source = SourceFile::new(
        "check.wex",
        "type Product = { name: String } client component ProductCard(product: Product) { view { text(product.name) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");

    assert_eq!(checked.components.len(), 1);
    assert!(checked.components[0]
        .checked_exprs
        .iter()
        .any(|expr| expr.type_name == "String" && expr.span.start < expr.span.end));
}

// Test scenario: rejects_unknown_field_on_declared_type.
#[test]
// Test helper: rejects_unknown_field_on_declared_type.
fn rejects_unknown_field_on_declared_type() {
    let source = SourceFile::new(
        "unknown-field.wex",
        "type Product = { name: String } client component ProductCard(product: Product) { view { text(product.unknown) } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("unknown field must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::UnknownField);
    assert!(diagnostic.message.contains("unknown"));
    assert!(diagnostic.cause.contains("Product"));
}

// Test scenario: rejects_unknown_prop_reference.
#[test]
// Test helper: rejects_unknown_prop_reference.
fn rejects_unknown_prop_reference() {
    let source = SourceFile::new(
        "unknown-prop.wex",
        "type Product = { name: String } client component ProductCard(product: Product) { view { text(other.name) } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("unknown prop must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::UnknownProp);
    assert!(diagnostic.message.contains("other"));
}

// Test scenario: rejects_direct_dom_ref_attribute.
#[test]
// Test helper: rejects_direct_dom_ref_attribute.
fn rejects_direct_dom_ref_attribute() {
    let source = SourceFile::new(
        "dom-ref.wex",
        "client component ProductCard() { view { button(ref: cardButton, aria-label: \"Add\") { text(\"Ajouter\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("DOM ref must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::DomRefEscapesLifetime);
    assert!(diagnostic.contract.contains("DOM handle lifetime"));
    assert!(diagnostic.hint.contains("handles DOM opaques"));
}

// Test scenario: rejects_named_dom_ref_attribute_alias.
#[test]
// Test helper: rejects_named_dom_ref_attribute_alias.
fn rejects_named_dom_ref_attribute_alias() {
    let source = SourceFile::new(
        "dom-ref-alias.wex",
        "client component ProductCard() { view { div(dom-ref: cardRoot) { text(\"Root\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("DOM ref alias must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::DomRefEscapesLifetime);
    assert!(diagnostic.message.contains("dom-ref"));
}

// Test scenario: rejects_component_param_with_unknown_type.
#[test]
// Test helper: rejects_component_param_with_unknown_type.
fn rejects_component_param_with_unknown_type() {
    let source = SourceFile::new(
        "unknown-type.wex",
        "client component ProductCard(product: MissingType) { view { text(product.name) } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("unknown type must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::UnknownType);
    assert!(diagnostic.message.contains("MissingType"));
}

// Test scenario: rejects_type_decl_field_with_unknown_type.
#[test]
// Test helper: rejects_type_decl_field_with_unknown_type.
fn rejects_type_decl_field_with_unknown_type() {
    let source = SourceFile::new(
        "unknown-field-type.wex",
        "type Product = { name: MissingType } client component ProductCard(product: Product) { view { text(product.name) } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("unknown field type must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::UnknownType);
    assert!(diagnostic.message.contains("MissingType"));
}

// Test scenario: validates_fixture_against_scalar_alias_pattern_check.
#[test]
// Test helper: validates_fixture_against_scalar_alias_pattern_check.
fn validates_fixture_against_scalar_alias_pattern_check() {
    let source = SourceFile::new(
        "strict-fixture.wex",
        r#"type ProductId = String @pattern("prod_[0-9]+")
type Product = { id: ProductId name: String stock: Int active: Bool }
fixture ProductCard product { id: "prod_42" name: "Desk" stock: 3 active: true }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("fixture should satisfy schema");
}

// Test scenario: validates_table_fixture_against_array_state_schema.
#[test]
// Test helper: validates_table_fixture_against_array_state_schema.
fn validates_table_fixture_against_array_state_schema() {
    let source = SourceFile::new(
        "table-fixture.wex",
        r#"type ProductId = String @pattern("product-[0-9]+")
type Product = { id: ProductId name: String stock: Int active: Bool }
fixture ProductList products table {
  id	name	stock	active;
  "product-1"	"Keyboard"	12	true;
  "product-2"	"Mouse"	7	false;
}
page ProductList {
  state products: Array<Product> = []
  view {
    for product in products key product.id {
      article -> text(product.name)
    }
  }
}"#,
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("table fixture should satisfy array state schema");
}

// Test scenario: validates_fixture_against_length_and_numeric_scalar_alias_checks.
#[test]
// Test helper: validates_fixture_against_length_and_numeric_scalar_alias_checks.
fn validates_fixture_against_length_and_numeric_scalar_alias_checks() {
    let source = SourceFile::new(
        "strict-fixture-range.wex",
        r#"type ProductName = String @minLength(3) @maxLength(12)
type Stock = Int @min(0) @max(99)
type Product = { name: ProductName stock: Stock }
fixture ProductCard product { name: "Desk" stock: 3 }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("fixture should satisfy length and numeric checks");
}

// Test scenario: validates_fixture_against_literal_and_one_of_checks.
#[test]
// Test helper: validates_fixture_against_literal_and_one_of_checks.
fn validates_fixture_against_literal_and_one_of_checks() {
    let source = SourceFile::new(
        "strict-fixture-literals.wex",
        r#"type Visibility = String @oneOf("public", "private")
type Featured = Bool @literal(true)
type Rank = Int @oneOf(1, 2, 3)
type Product = { visibility: Visibility featured: Featured rank: Rank }
fixture ProductCard product { visibility: "public" featured: true rank: 2 }
client component ProductCard(product: Product) { view { text(product.visibility) } }"#,
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("fixture should satisfy literal union checks");
}

// Test scenario: rejects_fixture_scalar_alias_pattern_mismatch.
#[test]
// Test helper: rejects_fixture_scalar_alias_pattern_mismatch.
fn rejects_fixture_scalar_alias_pattern_mismatch() {
    let source = SourceFile::new(
        "strict-fixture-bad-pattern.wex",
        r#"type ProductId = String @pattern("prod_[0-9]+")
type Product = { id: ProductId name: String }
fixture ProductCard product { id: "bad_42" name: "Desk" }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("fixture pattern must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureCheckFailed);
    assert!(diagnostic.message.contains("product.id"));
}

// Test scenario: rejects_fixture_string_min_length_check_failure.
#[test]
// Test helper: rejects_fixture_string_min_length_check_failure.
fn rejects_fixture_string_min_length_check_failure() {
    let source = SourceFile::new(
        "strict-fixture-min-length.wex",
        r#"type ProductName = String @minLength(3)
type Product = { name: ProductName }
fixture ProductCard product { name: "TV" }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("minLength must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureCheckFailed);
    assert!(diagnostic.message.contains("minLength"));
    assert!(diagnostic.message.contains("product.name"));
}

// Test scenario: rejects_fixture_string_max_length_check_failure.
#[test]
// Test helper: rejects_fixture_string_max_length_check_failure.
fn rejects_fixture_string_max_length_check_failure() {
    let source = SourceFile::new(
        "strict-fixture-max-length.wex",
        r#"type ProductName = String @maxLength(4)
type Product = { name: ProductName }
fixture ProductCard product { name: "Standing desk" }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("maxLength must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureCheckFailed);
    assert!(diagnostic.message.contains("maxLength"));
    assert!(diagnostic.message.contains("product.name"));
}

// Test scenario: rejects_fixture_int_min_check_failure.
#[test]
// Test helper: rejects_fixture_int_min_check_failure.
fn rejects_fixture_int_min_check_failure() {
    let source = SourceFile::new(
        "strict-fixture-min.wex",
        r#"type Stock = Int @min(1)
type Product = { stock: Stock }
fixture ProductCard product { stock: 0 }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("min must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureCheckFailed);
    assert!(diagnostic.message.contains("min"));
    assert!(diagnostic.message.contains("product.stock"));
}

// Test scenario: rejects_fixture_int_max_check_failure.
#[test]
// Test helper: rejects_fixture_int_max_check_failure.
fn rejects_fixture_int_max_check_failure() {
    let source = SourceFile::new(
        "strict-fixture-max.wex",
        r#"type Stock = Int @max(9)
type Product = { stock: Stock }
fixture ProductCard product { stock: 10 }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("max must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureCheckFailed);
    assert!(diagnostic.message.contains("max"));
    assert!(diagnostic.message.contains("product.stock"));
}

// Test scenario: rejects_fixture_literal_check_failure.
#[test]
// Test helper: rejects_fixture_literal_check_failure.
fn rejects_fixture_literal_check_failure() {
    let source = SourceFile::new(
        "strict-fixture-literal-fail.wex",
        r#"type Featured = Bool @literal(true)
type Product = { featured: Featured }
fixture ProductCard product { featured: false }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("literal must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureCheckFailed);
    assert!(diagnostic.message.contains("literal"));
    assert!(diagnostic.message.contains("product.featured"));
}

// Test scenario: rejects_fixture_one_of_check_failure.
#[test]
// Test helper: rejects_fixture_one_of_check_failure.
fn rejects_fixture_one_of_check_failure() {
    let source = SourceFile::new(
        "strict-fixture-oneof-fail.wex",
        r#"type Visibility = String @oneOf("public", "private")
type Product = { visibility: Visibility }
fixture ProductCard product { visibility: "draft" }
client component ProductCard(product: Product) { view { text(product.visibility) } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("oneOf must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureCheckFailed);
    assert!(diagnostic.message.contains("oneOf"));
    assert!(diagnostic.message.contains("product.visibility"));
}

// Test scenario: rejects_fixture_unknown_extra_field.
#[test]
// Test helper: rejects_fixture_unknown_extra_field.
fn rejects_fixture_unknown_extra_field() {
    let source = SourceFile::new(
        "strict-fixture-extra.wex",
        r#"type Product = { name: String }
fixture ProductCard product { name: "Desk" extra: "nope" }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("extra fixture field must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureUnknownField);
    assert!(diagnostic.message.contains("product.extra"));
}

// Test scenario: validates_nested_object_and_array_fixture_values.
#[test]
// Test helper: validates_nested_object_and_array_fixture_values.
fn validates_nested_object_and_array_fixture_values() {
    let source = SourceFile::new(
        "strict-fixture-nested.wex",
        r#"type ProductTag = String @minLength(3)
type Dimensions = { width: Int height: Int }
type RelatedProduct = { id: ProductId }
type Product = { id: ProductId name: String dimensions: Dimensions tags: Array<ProductTag> related: Array<RelatedProduct> }
fixture ProductCard product { id: "prod_42" name: "Desk" dimensions: { width: 120 height: 80 } tags: ["desk", "office"] related: [{ id: "prod_1" }, { id: "prod_2" }] }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("nested fixture should satisfy schema");
}

// Test scenario: validates_fixture_array_with_option_values.
#[test]
// Test helper: validates_fixture_array_with_option_values.
fn validates_fixture_array_with_option_values() {
    let source = SourceFile::new(
        "strict-fixture-array-option.wex",
        r#"type CardId = String @pattern("card-[0-9]+")
type Card = { id: CardId title: String dueDate: Option<String> }
page Board {
  state cards: Array<Card> = []
  view {
    for card in cards key card.id {
      article {
        h3 -> text(card.title)
      }
    }
  }
}
fixture Board cards = [
  { id: "card-1" title: "One" dueDate: Some("2026-08-18") },
  { id: "card-2" title: "Two" dueDate: None }
]"#,
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("fixture array options should satisfy schema");
}

// Test scenario: rejects_nested_fixture_unknown_extra_field.
#[test]
// Test helper: rejects_nested_fixture_unknown_extra_field.
fn rejects_nested_fixture_unknown_extra_field() {
    let source = SourceFile::new(
        "strict-fixture-nested-extra.wex",
        r#"type Dimensions = { width: Int height: Int }
type Product = { dimensions: Dimensions }
fixture ProductCard product { dimensions: { width: 120 height: 80 depth: 40 } }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("nested extra field must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureUnknownField);
    assert!(diagnostic.message.contains("product.dimensions.depth"));
}

// Test scenario: rejects_nested_fixture_missing_required_field.
#[test]
// Test helper: rejects_nested_fixture_missing_required_field.
fn rejects_nested_fixture_missing_required_field() {
    let source = SourceFile::new(
        "strict-fixture-nested-missing.wex",
        r#"type Dimensions = { width: Int height: Int }
type Product = { dimensions: Dimensions }
fixture ProductCard product { dimensions: { width: 120 } }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("nested missing field must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureMissingField);
    assert!(diagnostic.message.contains("product.dimensions.height"));
}

// Test scenario: rejects_array_fixture_item_check_failure.
#[test]
// Test helper: rejects_array_fixture_item_check_failure.
fn rejects_array_fixture_item_check_failure() {
    let source = SourceFile::new(
        "strict-fixture-array-item-check.wex",
        r#"type ProductTag = String @minLength(3)
type Product = { tags: Array<ProductTag> }
fixture ProductCard product { tags: ["ok", "desk"] }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("array item check must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureCheckFailed);
    assert!(diagnostic.message.contains("product.tags[0]"));
}

// Test scenario: rejects_non_array_fixture_value_for_array_field.
#[test]
// Test helper: rejects_non_array_fixture_value_for_array_field.
fn rejects_non_array_fixture_value_for_array_field() {
    let source = SourceFile::new(
        "strict-fixture-array-shape.wex",
        r#"type Product = { tags: Array<String> }
fixture ProductCard product { tags: "desk" }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("array shape must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureTypeMismatch);
    assert!(diagnostic.message.contains("Array<String>"));
}

// Test scenario: rejects_fixture_missing_required_field.
#[test]
// Test helper: rejects_fixture_missing_required_field.
fn rejects_fixture_missing_required_field() {
    let source = SourceFile::new(
        "strict-fixture-missing.wex",
        r#"type Product = { id: ProductId name: String }
fixture ProductCard product { name: "Desk" }
client component ProductCard(product: Product) { view { text(product.name) } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("missing fixture field must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureMissingField);
    assert!(diagnostic.message.contains("product.id"));
}

// Test scenario: rejects_fixture_primitive_type_mismatch.
#[test]
// Test helper: rejects_fixture_primitive_type_mismatch.
fn rejects_fixture_primitive_type_mismatch() {
    let source = SourceFile::new(
        "strict-fixture-type-mismatch.wex",
        r#"type Product = { stock: Int }
fixture ProductCard product { stock: "3" }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("primitive type mismatch must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::FixtureTypeMismatch);
    assert!(diagnostic.message.contains("Int"));
    assert!(diagnostic.message.contains("String"));
}

// Test scenario: rejects_incompatible_type_check_on_scalar_alias.
#[test]
// Test helper: rejects_incompatible_type_check_on_scalar_alias.
fn rejects_incompatible_type_check_on_scalar_alias() {
    let source = SourceFile::new(
        "strict-fixture-invalid-check.wex",
        r#"type Stock = Int @pattern("[0-9]+")
type Product = { stock: Stock }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("invalid type check must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::InvalidTypeCheck);
    assert!(diagnostic.message.contains("pattern"));
}

// Test scenario: rejects_length_check_on_int_scalar_alias.
#[test]
// Test helper: rejects_length_check_on_int_scalar_alias.
fn rejects_length_check_on_int_scalar_alias() {
    let source = SourceFile::new(
        "strict-fixture-invalid-length-check.wex",
        r#"type Stock = Int @minLength(1)
type Product = { stock: Stock }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("invalid length check must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::InvalidTypeCheck);
    assert!(diagnostic.message.contains("minLength"));
}

// Test scenario: rejects_numeric_check_on_string_scalar_alias.
#[test]
// Test helper: rejects_numeric_check_on_string_scalar_alias.
fn rejects_numeric_check_on_string_scalar_alias() {
    let source = SourceFile::new(
        "strict-fixture-invalid-numeric-check.wex",
        r#"type ProductName = String @min(1)
type Product = { name: ProductName }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("invalid numeric check must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::InvalidTypeCheck);
    assert!(diagnostic.message.contains("min"));
}

// Test scenario: rejects_literal_check_with_incompatible_arg_type.
#[test]
// Test helper: rejects_literal_check_with_incompatible_arg_type.
fn rejects_literal_check_with_incompatible_arg_type() {
    let source = SourceFile::new(
        "strict-fixture-invalid-literal-check.wex",
        r#"type Visibility = String @literal(1)
type Product = { visibility: Visibility }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("invalid literal check must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::InvalidTypeCheck);
    assert!(diagnostic.message.contains("literal"));
}

// Test scenario: rejects_one_of_check_with_mixed_arg_types.
#[test]
// Test helper: rejects_one_of_check_with_mixed_arg_types.
fn rejects_one_of_check_with_mixed_arg_types() {
    let source = SourceFile::new(
        "strict-fixture-invalid-oneof-check.wex",
        r#"type Visibility = String @oneOf("public", 1)
type Product = { visibility: Visibility }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("invalid oneOf check must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::InvalidTypeCheck);
    assert!(diagnostic.message.contains("oneOf"));
}

// Test scenario: rejects_unknown_type_check_on_scalar_alias.
#[test]
// Test helper: rejects_unknown_type_check_on_scalar_alias.
fn rejects_unknown_type_check_on_scalar_alias() {
    let source = SourceFile::new(
        "strict-fixture-unknown-check.wex",
        r#"type ProductId = String @uuid()
type Product = { id: ProductId }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("unknown type check must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::InvalidTypeCheck);
    assert!(diagnostic.message.contains("uuid"));
}

// Test scenario: rejects_invalid_regex_pattern_on_scalar_alias.
#[test]
// Test helper: rejects_invalid_regex_pattern_on_scalar_alias.
fn rejects_invalid_regex_pattern_on_scalar_alias() {
    let source = SourceFile::new(
        "strict-fixture-invalid-regex.wex",
        r#"type ProductId = String @pattern("[")
type Product = { id: ProductId }
client component ProductCard(product: Product) { view { text("ok") } }"#,
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("invalid regex must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::InvalidTypeCheck);
    assert!(diagnostic.message.contains("pattern"));
}

// Test scenario: checker_consumes_name_graph_for_component_param_types.
#[test]
// Test helper: checker_consumes_name_graph_for_component_param_types.
fn checker_consumes_name_graph_for_component_param_types() {
    let source = SourceFile::new(
        "name-graph-param.wex",
        "type Product = { name: String } client component ProductCard(product: Product) { view { text(product.name) } }",
    );
    let program = parse_source(&source).expect("parse");
    let hir = lower_program_to_hir(&program);
    let mut graph = build_name_graph(&hir);
    graph.components[0].params[0].type_name = Some("MissingType".to_string());

    let diagnostic =
        check_hir_program_with_name_graph(&hir, &graph).expect_err("graph type must drive checker");

    assert_eq!(diagnostic.code, DiagnosticCode::UnknownType);
    assert!(diagnostic.message.contains("MissingType"));
}

// Test scenario: checker_consumes_name_graph_for_declared_field_types.
#[test]
// Test helper: checker_consumes_name_graph_for_declared_field_types.
fn checker_consumes_name_graph_for_declared_field_types() {
    let source = SourceFile::new(
        "name-graph-field.wex",
        "type Product = { name: String } client component ProductCard(product: Product) { view { text(product.name) } }",
    );
    let program = parse_source(&source).expect("parse");
    let hir = lower_program_to_hir(&program);
    let mut graph = build_name_graph(&hir);
    graph.types[0].fields[0].type_name = "Int".to_string();

    let checked = check_hir_program_with_name_graph(&hir, &graph).expect("check");

    assert!(checked.components[0]
        .checked_exprs
        .iter()
        .any(|expr| expr.type_name == "Int"));
}

// Test scenario: restores_outer_scope_after_match_some_binding.
#[test]
// Test helper: restores_outer_scope_after_match_some_binding.
fn restores_outer_scope_after_match_some_binding() {
    let source = SourceFile::new(
        "scope-restore.wex",
        "type Product = { description: Option<String> name: String } client component ProductCard(product: Product, description: Product) { view { match product.description { Some(description) { text(description) } None { fragment { } } } text(description.name) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");

    assert!(checked.components[0]
        .checked_exprs
        .iter()
        .any(|expr| expr.type_name == "String" && expr.span.start < expr.span.end));
}

// Test scenario: accepts_option_match_and_types_some_binding.
#[test]
// Test helper: accepts_option_match_and_types_some_binding.
fn accepts_option_match_and_types_some_binding() {
    let source = SourceFile::new(
        "option-match.wex",
        "type Product = { description: Option<String> } client component ProductCard(product: Product) { view { match product.description { Some(description) { text(description) } None { fragment { } } } } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");

    assert!(checked.components[0]
        .checked_exprs
        .iter()
        .any(|expr| expr.type_name == "String" && expr.span.start < expr.span.end));
}

// Test scenario: rejects_direct_field_access_on_option.
#[test]
// Test helper: rejects_direct_field_access_on_option.
fn rejects_direct_field_access_on_option() {
    let source = SourceFile::new(
        "option-direct.wex",
        "type Product = { description: Option<String> } client component ProductCard(product: Product) { view { text(product.description.length) } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("direct option access must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::OptionMustBeMatched);
    assert!(diagnostic.message.contains("Option"));
}

// Test scenario: rejects_option_match_on_non_option_type.
#[test]
// Test helper: rejects_option_match_on_non_option_type.
fn rejects_option_match_on_non_option_type() {
    let source = SourceFile::new(
        "match-string.wex",
        "type Product = { name: String } client component ProductCard(product: Product) { view { match product.name { Some(name) { text(name) } None { fragment { } } } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("match on non-option must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::OptionMustBeMatched);
    assert!(diagnostic.message.contains("String"));
}

// Test scenario: rejects_non_bool_if_condition.
#[test]
// Test helper: rejects_non_bool_if_condition.
fn rejects_non_bool_if_condition() {
    let source = SourceFile::new(
        "if-string.wex",
        "type Product = { name: String } client component ProductCard(product: Product) { view { if product.name { text(product.name) } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("if condition must be bool");

    assert_eq!(diagnostic.code, DiagnosticCode::ExpectedBoolCondition);
    assert!(diagnostic.message.contains("Bool"));
}

// Test scenario: rejects_non_bool_tailwind_condition.
#[test]
// Test helper: rejects_non_bool_tailwind_condition.
fn rejects_non_bool_tailwind_condition() {
    let source = SourceFile::new(
        "tw-string.wex",
        "type Product = { name: String } client component ProductCard(product: Product) { view { div(class: tw([ \"opacity-50\" when product.name ])) { text(product.name) } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("tailwind condition must be bool");

    assert_eq!(diagnostic.code, DiagnosticCode::ExpectedBoolCondition);
}

// Test scenario: accepts_disabled_bool_attribute.
#[test]
// Test helper: accepts_disabled_bool_attribute.
fn accepts_disabled_bool_attribute() {
    let source = SourceFile::new(
        "disabled-bool.wex",
        "type Product = { stock: Int } client component ProductCard(product: Product) { view { button(disabled: product.stock == 0) { text(\"Ajouter\") } } }",
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("check");
}

// Test scenario: rejects_disabled_string_attribute.
#[test]
// Test helper: rejects_disabled_string_attribute.
fn rejects_disabled_string_attribute() {
    let source = SourceFile::new(
        "disabled-string.wex",
        "client component ProductCard() { view { button(disabled: \"false\") { text(\"Ajouter\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("disabled must be bool");

    assert_eq!(diagnostic.code, DiagnosticCode::AttributeTypeMismatch);
    assert!(diagnostic.message.contains("Bool"));
    assert!(diagnostic.message.contains("String"));
}

// Test scenario: accepts_onclick_lambda_as_storage_handler.
#[test]
// Test helper: accepts_onclick_lambda_as_storage_handler.
fn accepts_onclick_lambda_as_storage_handler() {
    let source = SourceFile::new(
        "handler.wex",
        "type Product = { id: ProductId } client component ProductCard(product: Product, cart: CartActions) { view { button(onClick: event => cart.add(product.id)) { text(\"Ajouter\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");

    assert_eq!(checked.components[0].handlers.len(), 1);
    assert_eq!(checked.components[0].handlers[0].event_name, "onClick");
    assert_eq!(checked.components[0].handlers[0].effect, "storage");
}

// Test scenario: accepts_onclick_state_assignment_without_action_object.
#[test]
// Test helper: accepts_onclick_state_assignment_without_action_object.
fn accepts_onclick_state_assignment_without_action_object() {
    let source = SourceFile::new("counter.wex", CLICK_COUNTER_PAGE);
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");

    assert_eq!(checked.components[0].handlers.len(), 1);
    assert_eq!(checked.components[0].handlers[0].effect, "state");
    assert_eq!(
        checked.components[0].handlers[0].state_mutation.as_deref(),
        Some("count")
    );
}

// Test scenario: accepts_onclick_plus_equal_state_assignment.
#[test]
// Test helper: accepts_onclick_plus_equal_state_assignment.
fn accepts_onclick_plus_equal_state_assignment() {
    let source = SourceFile::new("counter.wex", CLICK_COUNTER_PLUS_EQUAL_PAGE);
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");

    assert_eq!(checked.components[0].handlers[0].effect, "state");
    assert_eq!(
        checked.components[0].handlers[0].state_mutation.as_deref(),
        Some("count")
    );
}

// Test scenario: accepts_oninput_state_handler_contract.
#[test]
// Test helper: accepts_oninput_state_handler_contract.
fn accepts_oninput_state_handler_contract() {
    let source = SourceFile::new(
        "input-counter.wex",
        "page InputCounter { state count: Int = 0 view { input(onInput: event => count += 1, aria-label: \"Filter\") text(count) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");

    assert_eq!(checked.components[0].handlers.len(), 1);
    assert_eq!(checked.components[0].handlers[0].event_name, "onInput");
    assert_eq!(checked.components[0].handlers[0].effect, "state");
    assert_eq!(
        checked.components[0].handlers[0].state_mutation.as_deref(),
        Some("count")
    );
}

// Test scenario: accepts_event_target_value_string_state_assignment.
#[test]
// Test helper: accepts_event_target_value_string_state_assignment.
fn accepts_event_target_value_string_state_assignment() {
    let source = SourceFile::new(
        "input-value.wex",
        "page SearchBox { state query: String = \"\" view { input(onInput: event => query = event.target.value, aria-label: \"Search\") text(query) } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");

    let handler = &checked.components[0].handlers[0];
    assert_eq!(handler.event_name, "onInput");
    assert_eq!(handler.effect, "state");
    assert_eq!(handler.state_mutation.as_deref(), Some("query"));
    assert_eq!(handler.state_mutation_type.as_deref(), Some("String"));
    assert_eq!(
        handler.state_mutation_value.as_deref(),
        Some("event.target.value")
    );
}

// Test scenario: accepts_declared_state_action_function_type.
#[test]
// Test helper: accepts_declared_state_action_function_type.
fn accepts_declared_state_action_function_type() {
    let source = SourceFile::new(
        "actions.wex",
        "type CounterActions = { increment: function(Int): Int uses state } client component ClickCounter(actions: CounterActions, count: Int) { view { button(onClick: event => actions.increment(count)) { text(\"Increment\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");

    assert_eq!(checked.components[0].handlers[0].effect, "state");
}

// Test scenario: rejects_onclick_render_time_action.
#[test]
// Test helper: rejects_onclick_render_time_action.
fn rejects_onclick_render_time_action() {
    let source = SourceFile::new(
        "render-time-action.wex",
        "type Product = { id: ProductId } client component ProductCard(product: Product, cart: CartActions) { view { button(onClick: cart.add(product.id)) { text(\"Ajouter\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("onClick must be lambda");

    assert_eq!(diagnostic.code, DiagnosticCode::HandlerMustBeLambda);
}

// Test scenario: rejects_runtime_effect_not_allowed.
#[test]
// Test helper: rejects_runtime_effect_not_allowed.
fn rejects_runtime_effect_not_allowed() {
    let source = SourceFile::new(
        "secret-effect.wex",
        "type Product = { id: ProductId } client component ProductCard(product: Product, secrets: SecretActions) { view { button(onClick: event => secrets.secret(product.id)) { text(\"Ajouter\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("secret effect must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::RuntimeEffectNotAllowed);
    assert!(diagnostic.message.contains("secret"));
}

// Test scenario: rejects_raw_html_without_trusted_type.
#[test]
// Test helper: rejects_raw_html_without_trusted_type.
fn rejects_raw_html_without_trusted_type() {
    let source = SourceFile::new(
        "raw-html.wex",
        "client component ProductCard(raw: RawHtml) { view { unsafeHtml(value: raw) } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("raw html must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::UnsafeHtml);
    assert!(diagnostic.contract.contains("unsafe_html"));
}

// Test scenario: accepts_trusted_html_escape_hatch.
#[test]
// Test helper: accepts_trusted_html_escape_hatch.
fn accepts_trusted_html_escape_hatch() {
    let source = SourceFile::new(
        "trusted-html.wex",
        "client component ProductCard(snippet: TrustedHtml) { view { unsafeHtml(value: snippet) } }",
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("trusted html should pass");
}

// Test scenario: rejects_javascript_href_literal.
#[test]
// Test helper: rejects_javascript_href_literal.
fn rejects_javascript_href_literal() {
    let source = SourceFile::new(
        "bad-url.wex",
        "client component ProductCard() { view { a(href: \"javascript:alert(1)\") { text(\"x\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("javascript href must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::DangerousUrl);
    assert!(diagnostic.contract.contains("url_checks"));
}

// Test scenario: rejects_inline_css_url_value.
#[test]
// Test helper: rejects_inline_css_url_value.
fn rejects_inline_css_url_value() {
    let source = SourceFile::new(
        "bad-css.wex",
        "client component ProductCard() { view { div(style: { background: url(javascript:alert); }) { text(\"x\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("unsafe css must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::UnsafeCss);
    assert!(diagnostic.contract.contains("unsafe_css"));
}

// Test scenario: accepts_inline_css_token_value.
#[test]
// Test helper: accepts_inline_css_token_value.
fn accepts_inline_css_token_value() {
    let source = SourceFile::new(
        "safe-css.wex",
        "client component ProductCard() { view { div(style: { gap: token(space.2); }) { text(\"x\") } } }",
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("safe css should pass");
}

// Test scenario: rejects_img_without_alt.
#[test]
// Test helper: rejects_img_without_alt.
fn rejects_img_without_alt() {
    let source = SourceFile::new(
        "missing-img-alt.wex",
        "client component ProductCard() { view { img(src: \"/product.png\") { } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("img without alt must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::MissingImgAlt);
    assert!(diagnostic.contract.contains("img_alt"));
    assert!(diagnostic.span.is_some());
}

// Test scenario: accepts_img_with_alt.
#[test]
// Test helper: accepts_img_with_alt.
fn accepts_img_with_alt() {
    let source = SourceFile::new(
        "img-alt.wex",
        "client component ProductCard() { view { img(src: \"/product.png\", alt: \"Photo produit\") { } } }",
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("img alt should pass");
}

// Test scenario: rejects_empty_button_without_accessible_name.
#[test]
// Test helper: rejects_empty_button_without_accessible_name.
fn rejects_empty_button_without_accessible_name() {
    let source = SourceFile::new(
        "empty-button.wex",
        "client component ProductCard() { view { button() { } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("empty button must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::MissingInteractiveName);
    assert!(diagnostic.contract.contains("interactive_names"));
}

// Test scenario: rejects_icon_only_button_without_accessible_name.
#[test]
// Test helper: rejects_icon_only_button_without_accessible_name.
fn rejects_icon_only_button_without_accessible_name() {
    let source = SourceFile::new(
        "icon-button.wex",
        "client component ProductCard() { view { button() { icon(name: \"cart\") { } } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("icon button must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::MissingInteractiveName);
}

// Test scenario: accepts_button_with_text_accessible_name.
#[test]
// Test helper: accepts_button_with_text_accessible_name.
fn accepts_button_with_text_accessible_name() {
    let source = SourceFile::new(
        "text-button.wex",
        "client component ProductCard() { view { button() { text(\"Ajouter\") } } }",
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("button text should pass");
}

// Test scenario: accepts_button_with_aria_label.
#[test]
// Test helper: accepts_button_with_aria_label.
fn accepts_button_with_aria_label() {
    let source = SourceFile::new(
        "aria-button.wex",
        "client component ProductCard() { view { button(aria-label: \"Ajouter au panier\") { icon(name: \"cart\") { } } } }",
    );
    let program = parse_source(&source).expect("parse");

    check_program(&program).expect("aria-label should pass");
}

// Test scenario: blocking_diagnostic_is_ai_ready.
#[test]
// Test helper: blocking_diagnostic_is_ai_ready.
fn blocking_diagnostic_is_ai_ready() {
    let source = SourceFile::new(
        "ai-ready-diagnostic.wex",
        "client component ProductCard() { view { button() { } } }",
    );
    let program = parse_source(&source).expect("parse");
    let diagnostic = check_program(&program).expect_err("diagnostic must fail");
    let cli = diagnostic.to_cli_string();
    let cli_json: serde_json::Value = serde_json::from_str(&cli).expect("diagnostic json");

    assert_eq!(diagnostic.code, DiagnosticCode::MissingInteractiveName);
    assert!(diagnostic.span.is_some());
    assert!(!diagnostic.message.is_empty());
    assert!(!diagnostic.contract.is_empty());
    assert!(!diagnostic.cause.is_empty());
    assert!(!diagnostic.hint.is_empty());
    assert_eq!(cli_json["schema_version"], DIAGNOSTIC_SCHEMA_VERSION);
    assert_eq!(cli_json["code"], "WEX0502_MISSING_INTERACTIVE_NAME");
    assert_eq!(cli_json["severity"], "error");
    assert!(cli_json["message"]
        .as_str()
        .expect("message")
        .contains("Contrôle interactif"));
    assert!(cli_json["span"]["start"].as_u64().is_some());
    assert!(cli_json["span"]["end"].as_u64().is_some());
    assert!(cli_json["contract"].as_str().expect("contract").len() > 3);
    assert!(cli_json["cause"].as_str().expect("cause").len() > 3);
    assert!(cli_json["hint"].as_str().expect("hint").len() > 3);
}

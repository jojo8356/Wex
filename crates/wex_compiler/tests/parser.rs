use wex_compiler::{
    emit_ast_json, parse_source, AttributeValue, DiagnosticCode, Expr, FixtureValue, Item,
    SourceFile, StyleItem, TypeCheckArg, TypeExpr, ViewNode,
};

// Test scenario: parses_strict_type_fields_with_spans.
#[test]
// Test helper: parses_strict_type_fields_with_spans.
fn parses_strict_type_fields_with_spans() {
    let source = SourceFile::new(
        "ProductCard.wex",
        "type Product = { id: ProductId name: String }",
    );
    let program = parse_source(&source).expect("program should parse");

    assert_eq!(program.items.len(), 1);
    let Item::Type(type_decl) = &program.items[0] else {
        panic!("expected type declaration");
    };

    assert_eq!(type_decl.name.name, "Product");
    assert_eq!(type_decl.fields.len(), 2);
    assert_eq!(type_decl.fields[0].name.name, "id");
    assert_eq!(
        type_decl.fields[0].type_expr,
        TypeExpr {
            name: "ProductId".to_string(),
            args: Vec::new(),
            span: type_decl.fields[0].type_expr.span
        }
    );
    assert_eq!(type_decl.fields[1].name.name, "name");
    assert_eq!(type_decl.fields[1].type_expr.name, "String");
    assert_eq!(type_decl.span.start, 0);
    assert_eq!(type_decl.span.end, source.text().len());
}

// Test scenario: parses_scalar_alias_type_with_pattern_check.
#[test]
// Test helper: parses_scalar_alias_type_with_pattern_check.
fn parses_scalar_alias_type_with_pattern_check() {
    let source = SourceFile::new(
        "strict-types.wex",
        r#"type ProductId = String @pattern("prod_[0-9]+")"#,
    );
    let program = parse_source(&source).expect("scalar alias should parse");

    let Item::Type(type_decl) = &program.items[0] else {
        panic!("expected type declaration");
    };
    let alias = type_decl.alias.as_ref().expect("alias");
    assert!(type_decl.fields.is_empty());
    assert_eq!(type_decl.name.name, "ProductId");
    assert_eq!(alias.base.display_name(), "String");
    assert_eq!(alias.checks[0].name.name, "pattern");
    assert!(matches!(
        &alias.checks[0].args[0],
        TypeCheckArg::String(value, _) if value == "prod_[0-9]+"
    ));

    let json = emit_ast_json(&program);
    assert!(json.contains(r#""shape":"alias""#));
    assert!(json.contains(r#""base_type":"String""#));
    assert!(json.contains(r#""name":"pattern""#));
}

// Test scenario: parses_literal_and_one_of_type_checks_with_bool_args.
#[test]
// Test helper: parses_literal_and_one_of_type_checks_with_bool_args.
fn parses_literal_and_one_of_type_checks_with_bool_args() {
    let source = SourceFile::new(
        "strict-literals.wex",
        r#"type Visibility = String @oneOf("public", "private")
type Featured = Bool @literal(true)"#,
    );
    let program = parse_source(&source).expect("program should parse");

    let Item::Type(visibility) = &program.items[0] else {
        panic!("expected visibility type");
    };
    let visibility_alias = visibility.alias.as_ref().expect("visibility alias");
    assert_eq!(visibility_alias.checks[0].name.name, "oneOf");
    assert_eq!(visibility_alias.checks[0].args.len(), 2);

    let Item::Type(featured) = &program.items[1] else {
        panic!("expected featured type");
    };
    let featured_alias = featured.alias.as_ref().expect("featured alias");
    assert!(matches!(
        &featured_alias.checks[0].args[0],
        TypeCheckArg::Bool(true, _)
    ));
}

// Test scenario: parses_client_component_shell_with_view.
#[test]
// Test helper: parses_client_component_shell_with_view.
fn parses_client_component_shell_with_view() {
    let source = SourceFile::new(
        "ProductCard.wex",
        "client component ProductCard(product: Product, cart: CartActions) { view { article() { text(\"Product\") } } }",
    );
    let program = parse_source(&source).expect("program should parse");

    assert_eq!(program.items.len(), 1);
    let Item::ClientComponent(component) = &program.items[0] else {
        panic!("expected client component");
    };

    assert_eq!(component.name.name, "ProductCard");
    assert_eq!(component.params.len(), 2);
    assert_eq!(component.params[0].name.name, "product");
    assert_eq!(component.params[0].type_expr.name, "Product");
    assert_eq!(component.params[1].name.name, "cart");
    assert_eq!(component.params[1].type_expr.name, "CartActions");
    assert!(component.body.style_scoped.is_none());
    assert!(component.body.view.span.end > component.body.view.span.start);
}

// Test scenario: parses_client_component_shell_with_optional_style_scoped.
#[test]
// Test helper: parses_client_component_shell_with_optional_style_scoped.
fn parses_client_component_shell_with_optional_style_scoped() {
    let source = SourceFile::new(
        "ProductCard.wex",
        "client component ProductCard(product: Product) { view { } style scoped { productCard { display: flex; } } }",
    );
    let program = parse_source(&source).expect("program should parse");

    let Item::ClientComponent(component) = &program.items[0] else {
        panic!("expected client component");
    };

    assert!(component.body.style_scoped.is_some());
}

// Test scenario: parses_page_with_internal_state_and_optional_element_parens.
#[test]
// Test helper: parses_page_with_internal_state_and_optional_element_parens.
fn parses_page_with_internal_state_and_optional_element_parens() {
    let source = SourceFile::new(
        "ClickCounter.wex",
        "page ClickCounter { state count: Int = 0 view { h1 { text(\"Click counter\") } button(onClick: event => count += 1) { text(\"Increment\") } text(count) } }",
    );
    let program = parse_source(&source).expect("page should parse");

    assert_eq!(program.items.len(), 1);
    let Item::Page(page) = &program.items[0] else {
        panic!("expected page declaration");
    };

    assert_eq!(page.name.name, "ClickCounter");
    assert_eq!(page.states.len(), 1);
    assert_eq!(page.states[0].component.name, "ClickCounter");
    assert_eq!(page.states[0].target.name, "count");
    assert_eq!(page.states[0].type_expr.display_name(), "Int");
    let ViewNode::Element(heading) = &page.body.view.nodes[0] else {
        panic!("expected heading element");
    };
    assert_eq!(heading.tag.name, "h1");
    assert!(heading.attributes.is_empty());

    let json = emit_ast_json(&program);
    assert!(json.contains(r#""kind":"page","name":"ClickCounter""#));
    assert!(json.contains(r#""states":[{"target":"count","type_name":"Int"}]"#));
}

// Test scenario: parses_compact_single_child_element_arrow.
#[test]
// Test helper: parses_compact_single_child_element_arrow.
fn parses_compact_single_child_element_arrow() {
    let source = SourceFile::new(
        "CompactView.wex",
        "page CompactView { state title: String = \"Hello\" view { article { h3 -> text(title) } } }",
    );
    let program = parse_source(&source).expect("compact child syntax should parse");
    let Item::Page(page) = &program.items[0] else {
        panic!("expected page declaration");
    };
    let ViewNode::Element(article) = &page.body.view.nodes[0] else {
        panic!("expected article");
    };
    let ViewNode::Element(heading) = &article.children[0] else {
        panic!("expected heading");
    };

    assert_eq!(heading.tag.name, "h3");
    assert_eq!(heading.children.len(), 1);
    assert!(
        matches!(&heading.children[0], ViewNode::Text(text) if matches!(&text.value, Expr::Identifier(identifier) if identifier.name == "title"))
    );

    let json = emit_ast_json(&program);
    assert!(json.contains(r#""tag":"h3""#));
    assert!(json.contains(r#""kind":"text""#));
}

// Test scenario: rejects_more_than_one_page_per_file.
#[test]
// Test helper: rejects_more_than_one_page_per_file.
fn rejects_more_than_one_page_per_file() {
    let source = SourceFile::new(
        "two-pages.wex",
        "page Home { view { text(\"Home\") } } page About { view { text(\"About\") } }",
    );
    let diagnostic = parse_source(&source).expect_err("two pages must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::ExpectedToken);
    assert!(diagnostic.message.contains("at most one `page`"));
}

// Test scenario: parses_fixture_decl.
#[test]
// Test helper: parses_fixture_decl.
fn parses_fixture_decl() {
    let source = SourceFile::new(
        "ProductList.wex",
        r#"fixture ProductList products { id: "product-42" name: "Real Product" }"#,
    );
    let program = parse_source(&source).expect("fixture should parse");

    assert_eq!(program.items.len(), 1);
    let Item::Fixture(fixture) = &program.items[0] else {
        panic!("expected fixture declaration");
    };

    assert_eq!(fixture.component.name, "ProductList");
    assert_eq!(fixture.target.name, "products");
    assert_eq!(fixture.fields.len(), 2);
    assert_eq!(fixture.fields[0].name.name, "id");
    assert!(matches!(
        &fixture.fields[0].value,
        FixtureValue::String(value, _) if value == "product-42"
    ));
    assert_eq!(fixture.fields[1].name.name, "name");
    assert_eq!(fixture.fields[1].value.as_string(), "Real Product");

    let json = emit_ast_json(&program);
    assert!(json.contains(r#""kind":"fixture""#));
    assert!(json.contains(r#""component":"ProductList""#));
    assert!(json.contains(r#""target":"products""#));
    assert!(json.contains(r#""name":"id","value":"product-42""#));
}

// Test scenario: parses_nested_object_and_array_fixture_values.
#[test]
// Test helper: parses_nested_object_and_array_fixture_values.
fn parses_nested_object_and_array_fixture_values() {
    let source = SourceFile::new(
        "NestedFixture.wex",
        r#"fixture ProductCard product { name: "Desk" dimensions: { width: 120 height: 80 } tags: ["desk", "office"] related: [{ id: "prod_1" }, { id: "prod_2" }] }"#,
    );
    let program = parse_source(&source).expect("fixture should parse");

    let Item::Fixture(fixture) = &program.items[0] else {
        panic!("expected fixture declaration");
    };
    assert_eq!(fixture.fields.len(), 4);

    let FixtureValue::Object(dimensions, _) = &fixture.fields[1].value else {
        panic!("expected object fixture value");
    };
    assert_eq!(dimensions[0].name.name, "width");
    assert!(matches!(dimensions[0].value, FixtureValue::Int(120, _)));

    let FixtureValue::Array(tags, _) = &fixture.fields[2].value else {
        panic!("expected array fixture value");
    };
    assert_eq!(tags.len(), 2);
    assert!(matches!(&tags[0], FixtureValue::String(value, _) if value == "desk"));

    let FixtureValue::Array(related, _) = &fixture.fields[3].value else {
        panic!("expected related array");
    };
    assert!(matches!(&related[0], FixtureValue::Object(_, _)));

    let json = emit_ast_json(&program);
    assert!(json.contains(r#""value_node":{"kind":"object","fields":["#));
    assert!(json.contains(r#""value_node":{"kind":"array","items":["#));
}

// Test scenario: parses_fixture_array_declaration_as_multiple_fixtures.
#[test]
// Test helper: parses_fixture_array_declaration_as_multiple_fixtures.
fn parses_fixture_array_declaration_as_multiple_fixtures() {
    let source = SourceFile::new(
        "FixtureArray.wex",
        r#"fixture ProductList products = [{ id: "product-1" name: "One" }, { id: "product-2" name: "Two" }]"#,
    );
    let program = parse_source(&source).expect("fixture array should parse");

    assert_eq!(program.items.len(), 2);
    let Item::Fixture(first) = &program.items[0] else {
        panic!("expected first fixture");
    };
    let Item::Fixture(second) = &program.items[1] else {
        panic!("expected second fixture");
    };
    assert_eq!(first.fields[0].value.as_string(), "product-1");
    assert_eq!(second.fields[0].value.as_string(), "product-2");
}

// Test scenario: parses_fixture_table_declaration_as_multiple_fixtures.
#[test]
// Test helper: parses_fixture_table_declaration_as_multiple_fixtures.
fn parses_fixture_table_declaration_as_multiple_fixtures() {
    let source = SourceFile::new(
        "FixtureTable.wex",
        r#"fixture ProductList products table {
  id	name	stock	active;
  "product-1"	"Keyboard"	12	true;
  "product-2"	"Mouse"	7	false;
}"#,
    );
    let program = parse_source(&source).expect("fixture table should parse");

    assert_eq!(program.items.len(), 2);
    let Item::Fixture(first) = &program.items[0] else {
        panic!("expected first fixture");
    };
    let Item::Fixture(second) = &program.items[1] else {
        panic!("expected second fixture");
    };
    assert_eq!(first.fields[0].name.name, "id");
    assert_eq!(first.fields[0].value.as_string(), "product-1");
    assert_eq!(first.fields[1].value.as_string(), "Keyboard");
    assert!(matches!(first.fields[2].value, FixtureValue::Int(12, _)));
    assert!(matches!(first.fields[3].value, FixtureValue::Bool(true, _)));
    assert_eq!(second.fields[0].value.as_string(), "product-2");
}

// Test scenario: parses_top_level_scoped_style_file.
#[test]
// Test helper: parses_top_level_scoped_style_file.
fn parses_top_level_scoped_style_file() {
    let source = SourceFile::new(
        "WexBoard.styles.wex",
        r#"style scoped {
  boardShell {
    display: grid;
  }
}"#,
    );
    let program = parse_source(&source).expect("top-level style should parse");

    assert_eq!(program.items.len(), 1);
    let Item::Style(style) = &program.items[0] else {
        panic!("expected style item");
    };
    assert_eq!(style.items.len(), 1);
    let json = emit_ast_json(&program);
    assert!(json.contains(r#""kind":"style""#));
    assert!(json.contains(r#""selector":"boardShell""#));
}

// Test scenario: parses_design_token_sheet.
#[test]
// Test helper: parses_design_token_sheet.
fn parses_design_token_sheet() {
    let source = SourceFile::new(
        "WexBoard.tokens.wex",
        r#"tokens WexBoard {
  space.1: 4px;
  color.surface: white;
}"#,
    );
    let program = parse_source(&source).expect("tokens should parse");

    assert_eq!(program.items.len(), 1);
    let Item::Tokens(tokens) = &program.items[0] else {
        panic!("expected tokens item");
    };
    assert_eq!(tokens.component.name, "WexBoard");
    assert_eq!(tokens.tokens[0].name, "space.1");
    assert_eq!(tokens.tokens[0].value, "4px");
    assert_eq!(tokens.tokens[1].name, "color.surface");
    let json = emit_ast_json(&program);
    assert!(json.contains(r#""kind":"tokens""#));
    assert!(json.contains(r#""name":"space.1","value":"4px""#));
}

// Test scenario: parses_fixture_repeat_declaration_with_index_interpolation.
#[test]
// Test helper: parses_fixture_repeat_declaration_with_index_interpolation.
fn parses_fixture_repeat_declaration_with_index_interpolation() {
    let source = SourceFile::new(
        "FixtureRepeat.wex",
        r#"fixture ProductList products repeat 3 { id: "product-{index_1}" name: "Product {index}" }"#,
    );
    let program = parse_source(&source).expect("fixture repeat should parse");

    assert_eq!(program.items.len(), 3);
    let Item::Fixture(first) = &program.items[0] else {
        panic!("expected first fixture");
    };
    let Item::Fixture(third) = &program.items[2] else {
        panic!("expected third fixture");
    };
    assert_eq!(first.fields[0].value.as_string(), "product-1");
    assert_eq!(first.fields[1].value.as_string(), "Product 0");
    assert_eq!(third.fields[0].value.as_string(), "product-3");
}

// Test scenario: parses_option_fixture_values.
#[test]
// Test helper: parses_option_fixture_values.
fn parses_option_fixture_values() {
    let source = SourceFile::new(
        "FixtureOption.wex",
        r#"fixture ProductCard product { dueDate: Some("2026-08-18") archivedAt: None }"#,
    );
    let program = parse_source(&source).expect("fixture options should parse");
    let Item::Fixture(fixture) = &program.items[0] else {
        panic!("expected fixture");
    };

    assert_eq!(fixture.fields[0].value.as_string(), "2026-08-18");
    assert!(matches!(fixture.fields[1].value, FixtureValue::None(_)));
}

// Test scenario: parses_state_decl.
#[test]
// Test helper: parses_state_decl.
fn parses_state_decl() {
    let source = SourceFile::new(
        "ProductList.wex",
        "state ProductList products: Array<Product>",
    );
    let program = parse_source(&source).expect("state should parse");

    assert_eq!(program.items.len(), 1);
    let Item::State(state) = &program.items[0] else {
        panic!("expected state declaration");
    };

    assert_eq!(state.component.name, "ProductList");
    assert_eq!(state.target.name, "products");
    assert_eq!(state.type_expr.display_name(), "Array<Product>");
    assert_eq!(state.span.start, 0);
    assert_eq!(state.span.end, source.text().len());

    let json = emit_ast_json(&program);
    assert!(json.contains(r#""kind":"state""#));
    assert!(json.contains(r#""component":"ProductList""#));
    assert!(json.contains(r#""target":"products""#));
    assert!(json.contains(r#""type_name":"Array<Product>""#));
}

// Test scenario: parses_state_assignment_handler_and_declared_state_action_type.
#[test]
// Test helper: parses_state_assignment_handler_and_declared_state_action_type.
fn parses_state_assignment_handler_and_declared_state_action_type() {
    let source = SourceFile::new(
        "ClickCounter.wex",
        "type CounterActions = { increment: function(Int): Int uses state } page ClickCounter { state count: Int = 0 view { button(onClick: event => count = count + 1) { text(\"Increment\") } text(count) } }",
    );
    let program = parse_source(&source).expect("program should parse");

    let Item::Type(actions) = &program.items[0] else {
        panic!("expected actions type");
    };
    assert_eq!(actions.fields[0].name.name, "increment");
    assert_eq!(
        actions.fields[0].type_expr.display_name(),
        "function(Int): Int uses state"
    );

    let Item::Page(page) = &program.items[1] else {
        panic!("expected page");
    };
    let ViewNode::Element(button) = &page.body.view.nodes[0] else {
        panic!("expected button");
    };
    assert_eq!(button.attributes[0].name.name, "onClick");
}

// Test scenario: parses_plus_equal_handler_as_state_assignment_sugar.
#[test]
// Test helper: parses_plus_equal_handler_as_state_assignment_sugar.
fn parses_plus_equal_handler_as_state_assignment_sugar() {
    let source = SourceFile::new(
        "ClickCounter.wex",
        "page ClickCounter { state count: Int = 0 view { button(onClick: event => count += 1) { text(\"Increment\") } text(count) } }",
    );
    let program = parse_source(&source).expect("program should parse");
    let Item::Page(page) = &program.items[0] else {
        panic!("expected page");
    };
    let ViewNode::Element(button) = &page.body.view.nodes[0] else {
        panic!("expected button");
    };
    let AttributeValue::Expr(Expr::HandlerLambda { body, .. }) = &button.attributes[0].value else {
        panic!("expected handler lambda");
    };
    let Expr::Assignment { value, .. } = body.as_ref() else {
        panic!("expected desugared assignment");
    };

    assert!(matches!(
        value.as_ref(),
        Expr::Binary {
            op: wex_compiler::BinaryOp::Plus,
            ..
        }
    ));
}

// Test scenario: parses_seo_decl.
#[test]
// Test helper: parses_seo_decl.
fn parses_seo_decl() {
    let source = SourceFile::new(
        "seo.wex",
        r#"seo ProductCard { title: "ProductCard - Wex" description: "Fast static SEO" canonical: "https://wex.dev/product" lang: "fr" }"#,
    );
    let program = parse_source(&source).expect("seo should parse");

    assert_eq!(program.items.len(), 1);
    let Item::Seo(seo) = &program.items[0] else {
        panic!("expected seo declaration");
    };

    assert_eq!(seo.component.name, "ProductCard");
    assert_eq!(seo.fields.len(), 4);
    assert_eq!(seo.fields[0].name.name, "title");
    assert_eq!(seo.fields[0].value, "ProductCard - Wex");

    let json = emit_ast_json(&program);
    assert!(json.contains(r#""kind":"seo""#));
    assert!(json.contains(r#""component":"ProductCard""#));
    assert!(json.contains(r#""name":"canonical","value":"https://wex.dev/product""#));
}

// Test scenario: parses_view_elements_with_named_attributes_and_children.
#[test]
// Test helper: parses_view_elements_with_named_attributes_and_children.
fn parses_view_elements_with_named_attributes_and_children() {
    let source = SourceFile::new(
        "ProductCard.wex",
        "client component ProductCard(product: Product) { view { article(class: productCard, data-product-id: product.id) { img(src: product.imageUrl, alt: \"Photo\") div(aria-label: \"Infos\") { text(product.name) } button(disabled: product.stock == 0) { text(\"Ajouter\") } } } }",
    );
    let program = parse_source(&source).expect("program should parse");
    let Item::ClientComponent(component) = &program.items[0] else {
        panic!("expected client component");
    };

    let ViewNode::Element(article) = &component.body.view.nodes[0] else {
        panic!("expected article element");
    };

    assert_eq!(article.tag.name, "article");
    assert_eq!(article.attributes[0].name.name, "class");
    assert_eq!(article.attributes[1].name.name, "data-product-id");
    assert_eq!(article.children.len(), 3);
    assert!(article.span.end > article.children.last().expect("child").span_end());

    let ViewNode::Element(img) = &article.children[0] else {
        panic!("expected img element");
    };
    assert_eq!(img.tag.name, "img");
    assert_eq!(img.attributes[0].name.name, "src");
    assert_eq!(img.attributes[1].name.name, "alt");
}

// Test scenario: parses_view_if_else_and_match_nodes.
#[test]
// Test helper: parses_view_if_else_and_match_nodes.
fn parses_view_if_else_and_match_nodes() {
    let source = SourceFile::new(
        "ProductCard.wex",
        "client component ProductCard(product: Product, cart: CartActions) { view { if product.stock == 0 { button(disabled: true) { text(\"Indisponible\") } } else { button(onClick: event => cart.add(product.id)) { text(\"Ajouter\") } } match product.description { Some(description) { text(description) } None { fragment { } } } } }",
    );
    let program = parse_source(&source).expect("program should parse");
    let Item::ClientComponent(component) = &program.items[0] else {
        panic!("expected client component");
    };

    let ViewNode::If(if_node) = &component.body.view.nodes[0] else {
        panic!("expected if node");
    };
    assert!(matches!(if_node.condition, Expr::Binary { .. }));
    assert_eq!(if_node.then_branch.nodes.len(), 1);
    assert_eq!(if_node.else_branch.as_ref().expect("else").nodes.len(), 1);

    let ViewNode::Match(match_node) = &component.body.view.nodes[1] else {
        panic!("expected match node");
    };
    assert_eq!(match_node.arms.len(), 2);
    assert_eq!(match_node.arms[0].body.nodes.len(), 1);
    assert_eq!(match_node.arms[1].body.nodes.len(), 1);
}

// Test scenario: parses_inline_style_and_tailwind_attribute_values.
#[test]
// Test helper: parses_inline_style_and_tailwind_attribute_values.
fn parses_inline_style_and_tailwind_attribute_values() {
    let source = SourceFile::new(
        "styles.wex",
        "client component ProductCard(product: Product) { view { div(style: { display: flex; gap: token(space.2); }, class: tw([ \"grid gap-3\" \"opacity-50\" when product.stock == 0 ])) { text(product.name) } } }",
    );
    let program = parse_source(&source).expect("program should parse");
    let Item::ClientComponent(component) = &program.items[0] else {
        panic!("expected client component");
    };
    let ViewNode::Element(div) = &component.body.view.nodes[0] else {
        panic!("expected div element");
    };

    let AttributeValue::InlineStyle(inline_style) = &div.attributes[0].value else {
        panic!("expected inline style");
    };
    assert_eq!(inline_style.declarations.len(), 2);
    assert_eq!(inline_style.declarations[0].property.name, "display");

    let AttributeValue::Tailwind(tailwind) = &div.attributes[1].value else {
        panic!("expected tailwind class set");
    };
    assert_eq!(tailwind.items.len(), 2);
    assert!(tailwind.items[0].condition.is_none());
    assert!(tailwind.items[1].condition.is_some());
}

// Test scenario: parses_style_scoped_rules_and_media_rules.
#[test]
// Test helper: parses_style_scoped_rules_and_media_rules.
fn parses_style_scoped_rules_and_media_rules() {
    let source = SourceFile::new(
        "styles.wex",
        "client component ProductCard(product: Product) { view { div() { text(product.name) } } style scoped { productCard { display: grid; gap: token(space.2); } buyButton:disabled { opacity: .5; } @media screen { productCard { display: flex; } } } }",
    );
    let program = parse_source(&source).expect("program should parse");
    let Item::ClientComponent(component) = &program.items[0] else {
        panic!("expected client component");
    };
    let stylesheet = component.body.style_scoped.as_ref().expect("style scoped");

    assert_eq!(stylesheet.items.len(), 3);
    let StyleItem::Rule(rule) = &stylesheet.items[0] else {
        panic!("expected style rule");
    };
    assert_eq!(rule.selector, "productCard");
    assert_eq!(rule.declarations.len(), 2);
    let StyleItem::Media(media) = &stylesheet.items[2] else {
        panic!("expected media rule");
    };
    assert_eq!(media.rules.len(), 1);
}

// Test scenario: ast_json_is_machine_readable.
#[test]
// Test helper: ast_json_is_machine_readable.
fn ast_json_is_machine_readable() {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("program should parse");
    let json = emit_ast_json(&program);

    assert!(json.contains(r#""items":[{"kind":"type","name":"Product""#));
    assert!(json.contains(r#""kind":"client_component","name":"ProductCard""#));
    assert!(json.contains(r#""params":[{"name":"product","type_name":"Product"}"#));
    assert!(json.contains(r#""view_nodes":[{"kind":"element","tag":"article""#));
    assert!(json.contains(r#""style_scoped":["#));
}

// Test scenario: rejects_type_field_without_colon.
#[test]
// Test helper: rejects_type_field_without_colon.
fn rejects_type_field_without_colon() {
    let source = SourceFile::new("bad-type.wex", "type Product = { id ProductId }");
    let diagnostic = parse_source(&source).expect_err("field without colon must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::ExpectedTypeFieldColon);
    assert!(diagnostic.message.contains("field: Type"));
    assert!(diagnostic.hint.contains("id: ProductId"));
}

// Test scenario: rejects_client_component_without_view.
#[test]
// Test helper: rejects_client_component_without_view.
fn rejects_client_component_without_view() {
    let source = SourceFile::new(
        "missing-view.wex",
        "client component ProductCard(product: Product) { }",
    );
    let diagnostic = parse_source(&source).expect_err("view is required");

    assert_eq!(diagnostic.code, DiagnosticCode::MissingViewBlock);
    assert!(diagnostic.message.contains("view"));
    assert!(diagnostic.contract.contains("client component"));
}

// Test scenario: rejects_unexpected_view_node.
#[test]
// Test helper: rejects_unexpected_view_node.
fn rejects_unexpected_view_node() {
    let source = SourceFile::new(
        "bad-view.wex",
        "client component ProductCard(product: Product) { view { : } }",
    );
    let diagnostic = parse_source(&source).expect_err("unexpected view node must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::UnexpectedViewNode);
    assert!(diagnostic.contract.contains("View grammar"));
}

// Test scenario: rejects_invalid_match_pattern.
#[test]
// Test helper: rejects_invalid_match_pattern.
fn rejects_invalid_match_pattern() {
    let source = SourceFile::new(
        "bad-match.wex",
        "client component ProductCard(product: Product) { view { match product.description { Other(description) { text(description) } } } }",
    );
    let diagnostic = parse_source(&source).expect_err("invalid match pattern must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::InvalidMatchPattern);
}

// Test scenario: rejects_missing_view_block_close.
#[test]
// Test helper: rejects_missing_view_block_close.
fn rejects_missing_view_block_close() {
    let source = SourceFile::new(
        "missing-close.wex",
        "client component ProductCard(product: Product) { view { article() { text(\"Product\") } ",
    );
    let diagnostic = parse_source(&source).expect_err("missing block close must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::MissingBlockClose);
    assert!(diagnostic.contract.contains("Block grammar"));
}

// Test scenario: rejects_missing_attribute_value_without_panic.
#[test]
// Test helper: rejects_missing_attribute_value_without_panic.
fn rejects_missing_attribute_value_without_panic() {
    let source = SourceFile::new(
        "missing-value.wex",
        "client component ProductCard(product: Product) { view { article(class:",
    );
    let diagnostic = parse_source(&source).expect_err("missing expression must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::ExpectedToken);
    assert!(diagnostic.contract.contains("Expression grammar"));
}

// Test scenario: rejects_post_mvp_style_call_syntax.
#[test]
// Test helper: rejects_post_mvp_style_call_syntax.
fn rejects_post_mvp_style_call_syntax() {
    let source = SourceFile::new(
        "style-call.wex",
        "client component ProductCard(product: Product) { view { div(style(display: flex)) { text(product.name) } } }",
    );
    let diagnostic = parse_source(&source).expect_err("style call must fail");

    assert_eq!(diagnostic.code, DiagnosticCode::StyleCallPostMvp);
    assert!(diagnostic.message.contains("post-MVP"));
}

// Test helper trait for querying view node span ends.
trait ViewNodeTestExt {
    // Returns the end offset for any view node variant.
    fn span_end(&self) -> usize;
}

// Test helper implementation for view node span end queries.
impl ViewNodeTestExt for ViewNode {
    // Returns the variant-specific span end.
    fn span_end(&self) -> usize {
        match self {
            ViewNode::Element(node) => node.span.end,
            ViewNode::Text(node) => node.span.end,
            ViewNode::Fragment(node) => node.span.end,
            ViewNode::If(node) => node.span.end,
            ViewNode::For(node) => node.span.end,
            ViewNode::Match(node) => node.span.end,
        }
    }
}

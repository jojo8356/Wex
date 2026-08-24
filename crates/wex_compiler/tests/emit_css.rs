use wex_compiler::{
    check_program, emit_css, emit_css_plan_json, lower_program_to_render_ir, parse_source,
    plan_css, CssEmitError, SourceFile,
};

// Test scenario: product_card_emits_scoped_css_and_media_queries.
#[test]
// Test helper: product_card_emits_scoped_css_and_media_queries.
fn product_card_emits_scoped_css_and_media_queries() {
    let plan = product_card_css_plan();
    let css = emit_css(&plan);

    assert!(css.contains(".productCard {"));
    assert!(css.contains("display: grid;"));
    assert!(css.contains(":root {"));
    assert!(css.contains("--wex-space-2: 8px;"));
    assert!(css.contains("gap: var(--wex-space-2);"));
    assert!(css.contains(".buyButton:disabled {"));
    assert!(css.contains("opacity: .5;"));
    assert!(css.contains("@media screen {"));
    assert!(css.contains(".productCard {"));
    assert!(css.contains("display: flex;"));
}

// Test scenario: product_card_collects_checked_inline_style.
#[test]
// Test helper: product_card_collects_checked_inline_style.
fn product_card_collects_checked_inline_style() {
    let plan = product_card_css_plan();

    assert_eq!(plan.inline_styles.len(), 1);
    let inline = &plan.inline_styles[0];
    assert!(inline
        .declarations
        .iter()
        .any(|declaration| declaration.property == "display" && declaration.value == "grid"));
    assert!(inline.declarations.iter().any(|declaration| {
        declaration.property == "gap" && declaration.value == "var(--wex-space-2)"
    }));
}

// Test scenario: missing_scoped_class_returns_css_emit_error.
#[test]
// Test helper: missing_scoped_class_returns_css_emit_error.
fn missing_scoped_class_returns_css_emit_error() {
    let source = SourceFile::new(
        "missing-class.wex",
        "client component MissingClass() { view { div(class: \"missingClass\") { text(\"x\") } } style scoped { knownClass { display: grid; } } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let err = plan_css(&render.components[0]).expect_err("missing class must fail");

    assert_eq!(
        err,
        CssEmitError {
            message: "Missing scoped CSS class `missingClass`.".to_string()
        }
    );
}

// Test scenario: unknown_design_token_returns_css_emit_error.
#[test]
// Test helper: unknown_design_token_returns_css_emit_error.
fn unknown_design_token_returns_css_emit_error() {
    let source = SourceFile::new(
        "missing-token.wex",
        "client component MissingToken() { view { div() { text(\"x\") } } style scoped { card { gap: token(space.9); } } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let err = plan_css(&render.components[0]).expect_err("missing token must fail");

    assert_eq!(
        err,
        CssEmitError {
            message: "Unknown design token `space.9`.".to_string()
        }
    );
}

// Test scenario: css_plan_json_is_machine_readable.
#[test]
// Test helper: css_plan_json_is_machine_readable.
fn css_plan_json_is_machine_readable() {
    let plan = product_card_css_plan();
    let json = emit_css_plan_json(&plan);

    assert!(json.contains(r#""component_name":"ProductCard""#));
    assert!(json.contains(r#""kind":"rule""#));
    assert!(json.contains(r#""selector":".productCard""#));
    assert!(json.contains(r#""kind":"media""#));
    assert!(json.contains(r#""tokens":["#));
    assert!(json.contains(r#""css_var":"--wex-space-2""#));
    assert!(json.contains(r#""inline_styles":["#));
    assert!(json.contains(r#""property":"display""#));
}

// Test helper: product_card_css_plan.
fn product_card_css_plan() -> wex_compiler::CssPlan {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    plan_css(&render.components[0]).expect("css plan")
}

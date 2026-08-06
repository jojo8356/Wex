use wex_compiler::{
    check_program, lower_program_to_render_ir, parse_source, plan_tailwind, split_interactivity,
    InteractivityKind, SourceFile, TailwindAdapterError,
};

// Test scenario: product_card_preserves_static_tailwind_classes_as_adapter.
#[test]
// Test helper: product_card_preserves_static_tailwind_classes_as_adapter.
fn product_card_preserves_static_tailwind_classes_as_adapter() {
    let (program, checked) = checked_product_card();
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let plan = plan_tailwind(&render.components[0]).expect("tailwind plan");

    assert!(plan.classes.iter().any(|class| {
        class.origin == "adapter"
            && class.classes
                == vec![
                    "product-card".to_string(),
                    "grid".to_string(),
                    "gap-3".to_string(),
                ]
            && class.condition.is_none()
    }));
}

// Test scenario: conditional_tailwind_class_keeps_checked_expr.
#[test]
// Test helper: conditional_tailwind_class_keeps_checked_expr.
fn conditional_tailwind_class_keeps_checked_expr() {
    let (program, checked) = checked_product_card();
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let plan = plan_tailwind(&render.components[0]).expect("tailwind plan");

    let conditional = plan
        .classes
        .iter()
        .find(|class| class.classes == vec!["opacity-50".to_string()])
        .expect("conditional class");
    let condition = conditional.condition.as_ref().expect("condition");
    assert_eq!(condition.type_name, "Bool");
    assert!(condition.span.start < condition.span.end);
}

// Test scenario: unknown_tailwind_class_returns_adapter_error.
#[test]
// Test helper: unknown_tailwind_class_returns_adapter_error.
fn unknown_tailwind_class_returns_adapter_error() {
    let source = SourceFile::new(
        "unknown-tailwind.wex",
        "client component BadTw() { view { div(class: tw([ \"unknown-madeup\" ])) { text(\"x\") } } }",
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let err = plan_tailwind(&render.components[0]).expect_err("unknown tailwind class");

    assert_eq!(
        err,
        TailwindAdapterError {
            message: "Unknown Tailwind class `unknown-madeup`.".to_string()
        }
    );
}

// Test scenario: interactivity_split_keeps_button_interactive_and_text_static.
#[test]
// Test helper: interactivity_split_keeps_button_interactive_and_text_static.
fn interactivity_split_keeps_button_interactive_and_text_static() {
    let (program, checked) = checked_product_card();
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let split = split_interactivity(&render.components[0]);

    assert!(split.nodes.iter().any(|node| {
        node.kind == InteractivityKind::Interactive && node.tag.as_deref() == Some("button")
    }));
    assert!(split
        .nodes
        .iter()
        .any(|node| node.kind == InteractivityKind::Static && node.tag.is_none()));
}

// Test helper: checked_product_card.
fn checked_product_card() -> (wex_compiler::Program, wex_compiler::CheckedProgram) {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    (program, checked)
}

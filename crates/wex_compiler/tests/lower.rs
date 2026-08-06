use wex_compiler::{
    check_program, emit_render_ir_json, lower_checked_program_to_typed_ir,
    lower_program_to_render_ir, lower_program_to_render_ir_with_typed_ir, parse_source,
    ClassBinding, RenderNode, RenderNodeKind, SourceFile, Staticness,
};

// Test scenario: lowers_product_card_to_render_component.
#[test]
// Test helper: lowers_product_card_to_render_component.
fn lowers_product_card_to_render_component() {
    let (program, checked) = checked_product_card();
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");

    assert_eq!(render.components.len(), 1);
    let component = &render.components[0];
    assert_eq!(component.name, "ProductCard");
    assert_eq!(component.props.len(), 2);
    assert!(component.styles.is_some());
    assert_eq!(component.handlers.len(), 1);
    assert!(component.evidence.checked);
    assert!(component.evidence.security_checked);
    assert!(component.evidence.accessibility_checked);
    assert!(component.root.span.start < component.root.span.end);
}

// Test scenario: render_element_nodes_have_node_ids_spans_and_evidence.
#[test]
// Test helper: render_element_nodes_have_node_ids_spans_and_evidence.
fn render_element_nodes_have_node_ids_spans_and_evidence() {
    let (program, checked) = checked_product_card();
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let nodes = flatten(&render.components[0].root);
    let elements = nodes
        .iter()
        .filter(|node| matches!(node.kind, RenderNodeKind::Element { .. }))
        .collect::<Vec<_>>();

    assert!(!elements.is_empty());
    assert!(elements.iter().all(|node| node.node_id.0 > 0));
    assert!(elements.iter().all(|node| node.span.start < node.span.end));
    assert!(elements.iter().all(|node| node.security.html_safe));
    assert!(elements
        .iter()
        .any(|node| node.accessibility.image_alt_present));
    assert!(elements
        .iter()
        .any(|node| node.accessibility.interactive_name_present));
}

// Test scenario: button_with_handler_becomes_interactive.
#[test]
// Test helper: button_with_handler_becomes_interactive.
fn button_with_handler_becomes_interactive() {
    let (program, checked) = checked_product_card();
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let nodes = flatten(&render.components[0].root);
    let interactive_button = nodes.iter().find(|node| {
        matches!(&node.kind, RenderNodeKind::Element { tag } if tag == "button")
            && node.staticness == Staticness::Interactive
    });

    assert!(interactive_button.is_some());
}

// Test scenario: product_stock_condition_is_preserved_in_render_ir.
#[test]
// Test helper: product_stock_condition_is_preserved_in_render_ir.
fn product_stock_condition_is_preserved_in_render_ir() {
    let (program, checked) = checked_product_card();
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let nodes = flatten(&render.components[0].root);

    assert!(nodes.iter().any(|node| {
        node.conditions.iter().any(|condition| {
            condition.type_name == "Bool" && condition.span.start < condition.span.end
        })
    }));
    assert!(nodes.iter().any(|node| {
        node.classes.iter().any(|class| {
            matches!(
                class,
                ClassBinding::Tailwind {
                    condition: Some(condition),
                    ..
                } if condition.type_name == "Bool"
            )
        })
    }));
}

// Test scenario: typed_ir_can_drive_render_lowering.
#[test]
// Test helper: typed_ir_can_drive_render_lowering.
fn typed_ir_can_drive_render_lowering() {
    let (program, checked) = checked_product_card();
    let typed = lower_checked_program_to_typed_ir(&checked);
    let from_checked = lower_program_to_render_ir(&program, &checked).expect("lower checked");
    let from_typed =
        lower_program_to_render_ir_with_typed_ir(&program, &typed).expect("lower typed");

    assert_eq!(from_typed, from_checked);
}

// Test scenario: render_ir_json_is_machine_readable.
#[test]
// Test helper: render_ir_json_is_machine_readable.
fn render_ir_json_is_machine_readable() {
    let (program, checked) = checked_product_card();
    let render = lower_program_to_render_ir(&program, &checked).expect("lower");
    let json = emit_render_ir_json(&render);

    assert!(json.contains(r#""components":[{"name":"ProductCard""#));
    assert!(json.contains(r#""kind":"element""#));
    assert!(json.contains(r#""staticness":"interactive""#));
    assert!(json.contains(r#""event_name":"onClick""#));
    assert!(json.contains(r#""security":{"html_safe":true"#));
    assert!(json.contains(r#""accessibility":{"#));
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

// Test helper: flatten.
fn flatten(root: &RenderNode) -> Vec<&RenderNode> {
    let mut nodes = vec![root];
    for child in &root.children {
        nodes.extend(flatten(child));
    }
    nodes
}

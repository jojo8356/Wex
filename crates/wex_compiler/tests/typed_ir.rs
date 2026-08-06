use wex_compiler::{
    check_program, emit_typed_ir_json, lower_checked_program_to_typed_ir, parse_source, SourceFile,
};

// Test scenario: typed_ir_preserves_checked_handlers.
#[test]
// Test helper: typed_ir_preserves_checked_handlers.
fn typed_ir_preserves_checked_handlers() {
    let typed = product_card_typed_ir();

    assert_eq!(typed.components.len(), 1);
    let component = &typed.components[0];
    assert_eq!(component.name, "ProductCard");
    assert!(component.expressions.len() > 1);
    assert_eq!(component.handlers.len(), 1);
    assert_eq!(component.handlers[0].event_name, "onClick");
    assert_eq!(component.handlers[0].payload_type, "Event");
    assert_eq!(component.handlers[0].effect, "storage");
}

// Test scenario: typed_ir_json_is_machine_readable.
#[test]
// Test helper: typed_ir_json_is_machine_readable.
fn typed_ir_json_is_machine_readable() {
    let json = emit_typed_ir_json(&product_card_typed_ir());

    assert!(json.contains(r#""name":"ProductCard""#));
    assert!(json.contains(r#""expression_count":"#));
    assert!(json.contains(r#""event_name":"onClick""#));
    assert!(json.contains(r#""effect":"storage""#));
}

// Test helper: product_card_typed_ir.
fn product_card_typed_ir() -> wex_compiler::TypedProgram {
    let source = SourceFile::new(
        "ProductCard.wex",
        include_str!("../../../fixtures/ProductCard.wex"),
    );
    let program = parse_source(&source).expect("parse");
    let checked = check_program(&program).expect("check");
    lower_checked_program_to_typed_ir(&checked)
}

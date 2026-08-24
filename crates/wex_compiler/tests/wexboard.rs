use wex_compiler::{
    check_program, emit_html, emit_patch_buffer_compact_json, emit_render_ir_json,
    lower_program_to_render_ir, parse_source, plan_html, plan_patch_from_wex_mir, plan_wex_mir,
    RenderNodeKind, SourceFile,
};

#[test]
// Test helper: wexboard_fixture_checks_seeded_board_model.
fn wexboard_fixture_checks_seeded_board_model() {
    let program = parse_source(&wexboard_source()).expect("parse WexBoard");
    let checked = check_program(&program).expect("check WexBoard");

    assert_eq!(checked.components.len(), 1);
    assert_eq!(checked.components[0].name, "WexBoard");
    assert_eq!(checked.components[0].handlers.len(), 2);
    assert!(checked.components[0]
        .handlers
        .iter()
        .any(|handler| handler.event_name == "onInput"
            && handler.state_mutation.as_deref() == Some("query")));
    assert!(checked.components[0]
        .handlers
        .iter()
        .any(|handler| handler.event_name == "onClick"
            && handler.state_mutation.as_deref() == Some("selectedDetail")));
}

#[test]
// Test helper: wexboard_render_ir_declares_keyed_card_repeats.
fn wexboard_render_ir_declares_keyed_card_repeats() {
    let program = parse_source(&wexboard_source()).expect("parse WexBoard");
    let checked = check_program(&program).expect("check WexBoard");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower WexBoard");
    let nodes = flatten(&render.components[0].root);
    let repeated = nodes
        .iter()
        .filter(|node| matches!(node.kind, RenderNodeKind::Repeated))
        .count();
    let json = emit_render_ir_json(&render);

    assert_eq!(repeated, 4);
    assert!(json.contains(r#""state_source":"state WexBoard cards: Array<Card>""#));
    assert!(json.contains(r#""key_expr":"card.id""#));
    assert!(json.contains(r#""snapshot_key":"card-1""#));
    assert!(json.contains(r#""snapshot_key":"card-6""#));
    assert!(json.contains(r#""conditions":["#));
    assert!(json.contains(r#""type_name":"Bool""#));
    assert!(json.contains(r#""template_html":"<article data-wex-node-id=\""#));
    assert!(json.contains(r#"data-card-id=\"{{card.id}}\""#));
    assert!(json.contains(r#"href=\"{{card.detailHref}}\""#));
    assert!(json.contains(r#"{{card.title}}"#));
    assert!(json.contains("Map board fixtures"));

    let html = emit_html(&plan_html(&render.components[0]).expect("html plan WexBoard"));
    assert!(html.contains(r#"href="/cards/card-3/""#));
    assert!(html.contains(r#"href="/tasks/new/backlog/""#));
    assert!(html.contains(r#"aria-label="Add ready card""#));
    assert!(!html.contains(r#"aria-label="Wire filter input details""#));
    assert!(!html.contains(r#"class="detailRoute""#));
    assert!(!html.contains(r#"class="drawer""#));
}

#[test]
// Test helper: wexboard_patch_plan_keeps_keyed_card_contract_visible.
fn wexboard_patch_plan_keeps_keyed_card_contract_visible() {
    let program = parse_source(&wexboard_source()).expect("parse WexBoard");
    let checked = check_program(&program).expect("check WexBoard");
    let render = lower_program_to_render_ir(&program, &checked).expect("lower WexBoard");
    let mir = plan_wex_mir(&render.components[0]).expect("plan Wex MIR");
    let patch = plan_patch_from_wex_mir(&mir);
    let compact = emit_patch_buffer_compact_json(&patch);

    assert_eq!(patch.component_name, "WexBoard");
    assert_eq!(patch.keyed_lists.len(), 4);
    assert!(patch
        .keyed_lists
        .iter()
        .all(|list| list.key_type == "CardId"
            && list.row_input_source == "state WexBoard cards: Array<Card>"
            && list.host_binding == "dom.apply_keyed_list_patch"));
    assert!(patch.buffers.iter().any(|buffer| !buffer.ops.is_empty()));
    assert!(compact.contains(r#""k":[["#));
    assert!(compact.contains(r#""CardId""#));
}

fn wexboard_source() -> SourceFile {
    SourceFile::new(
        "WexBoard.wex",
        [
            include_str!("../../../fixtures/WexBoard.types.wex"),
            include_str!("../../../fixtures/WexBoard.seo.wex"),
            include_str!("../../../fixtures/WexBoard.fixtures.wex"),
            include_str!("../../../fixtures/WexBoard.tokens.wex"),
            include_str!("../../../fixtures/WexBoard.styles.wex"),
            include_str!("../../../fixtures/WexBoard.wex"),
        ]
        .join("\n"),
    )
}

fn flatten(root: &wex_compiler::RenderNode) -> Vec<&wex_compiler::RenderNode> {
    let mut nodes = vec![root];
    for child in &root.children {
        nodes.extend(flatten(child));
    }
    nodes
}

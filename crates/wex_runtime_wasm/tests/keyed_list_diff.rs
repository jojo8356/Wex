use wex_runtime_wasm::{
    diff_keyed_list, keyed_list_patch_payload_compact_json, keyed_list_patch_payload_json,
    KeyedListDiffError, KeyedListItem, KeyedListPatchOp, KeyedListPatchOpKind,
};

// Test scenario: keyed_list_diff_emits_host_ordered_insert_move_update_delete_ops.
#[test]
// Test helper: keyed_list_diff_emits_host_ordered_insert_move_update_delete_ops.
fn keyed_list_diff_emits_host_ordered_insert_move_update_delete_ops() {
    let old = [
        item("a", "<article>A</article>"),
        item("b", "<article>B</article>"),
        item("c", "<article>C</article>"),
    ];
    let new = [
        item("b", "<article>B</article>"),
        item("d", "<article>D</article>"),
        item("a", "<article>A2</article>"),
    ];

    let ops = diff_keyed_list(&old, &new).expect("diff keyed list");

    assert_eq!(
        ops,
        vec![
            KeyedListPatchOp {
                op: KeyedListPatchOpKind::Move,
                key: "b",
                to_index: Some(0),
                html_template: None,
            },
            KeyedListPatchOp {
                op: KeyedListPatchOpKind::Insert,
                key: "d",
                to_index: Some(1),
                html_template: Some("<article>D</article>"),
            },
            KeyedListPatchOp {
                op: KeyedListPatchOpKind::Update,
                key: "a",
                to_index: None,
                html_template: Some("<article>A2</article>"),
            },
            KeyedListPatchOp {
                op: KeyedListPatchOpKind::Delete,
                key: "c",
                to_index: None,
                html_template: None,
            },
        ]
    );
    assert_eq!(apply_ops(&old, &ops), new);
    assert_eq!(
        keyed_list_patch_payload_compact_json(&ops),
        r#"[["m","b",0],["i","d",1,"<article>D</article>"],["u","a",null,"<article>A2</article>"],["d","c"]]"#
    );
    assert_eq!(
        keyed_list_patch_payload_json(&ops),
        r#"[{"op":"move","key":"b","to_index":0},{"op":"insert","key":"d","to_index":1,"html_template":"<article>D</article>"},{"op":"update","key":"a","html_template":"<article>A2</article>"},{"op":"delete","key":"c"}]"#
    );
}

// Test scenario: keyed_list_diff_returns_empty_for_identical_list.
#[test]
// Test helper: keyed_list_diff_returns_empty_for_identical_list.
fn keyed_list_diff_returns_empty_for_identical_list() {
    let old = [item("a", "<article>A</article>")];

    let ops = diff_keyed_list(&old, &old).expect("diff keyed list");

    assert!(ops.is_empty());
    assert_eq!(keyed_list_patch_payload_compact_json(&ops), "[]");
}

// Test scenario: keyed_list_diff_rejects_duplicate_old_keys.
#[test]
// Test helper: keyed_list_diff_rejects_duplicate_old_keys.
fn keyed_list_diff_rejects_duplicate_old_keys() {
    let err = diff_keyed_list(
        &[
            item("a", "<article>A</article>"),
            item("a", "<article>A2</article>"),
        ],
        &[item("a", "<article>A</article>")],
    )
    .expect_err("duplicate old key must fail");

    assert_eq!(err, KeyedListDiffError::DuplicateOldKey("a".to_string()));
}

// Test scenario: keyed_list_diff_rejects_duplicate_new_keys.
#[test]
// Test helper: keyed_list_diff_rejects_duplicate_new_keys.
fn keyed_list_diff_rejects_duplicate_new_keys() {
    let err = diff_keyed_list(
        &[item("a", "<article>A</article>")],
        &[
            item("a", "<article>A</article>"),
            item("a", "<article>A2</article>"),
        ],
    )
    .expect_err("duplicate new key must fail");

    assert_eq!(err, KeyedListDiffError::DuplicateNewKey("a".to_string()));
}

// Test scenario: keyed_list_patch_payloads_escape_json_strings.
#[test]
// Test helper: keyed_list_patch_payloads_escape_json_strings.
fn keyed_list_patch_payloads_escape_json_strings() {
    let ops = diff_keyed_list(
        &[],
        &[item(
            r#"a"b\c"#,
            "<article data-name=\"A\\B\">\nA</article>",
        )],
    )
    .expect("diff keyed list");

    assert_eq!(
        keyed_list_patch_payload_compact_json(&ops),
        r#"[["i","a\"b\\c",0,"<article data-name=\"A\\B\">\nA</article>"]]"#
    );
}

// Test helper: item.
fn item<'a>(key: &'a str, html_template: &'a str) -> KeyedListItem<'a> {
    KeyedListItem { key, html_template }
}

// Test helper: apply_ops.
fn apply_ops<'a>(
    old: &[KeyedListItem<'a>],
    ops: &[KeyedListPatchOp<'a>],
) -> Vec<KeyedListItem<'a>> {
    let mut current = old.to_vec();
    for op in ops {
        match op.op {
            KeyedListPatchOpKind::Insert => current.insert(
                op.to_index.expect("insert index"),
                item(op.key, op.html_template.expect("insert html")),
            ),
            KeyedListPatchOpKind::Delete => {
                let index = current
                    .iter()
                    .position(|item| item.key == op.key)
                    .expect("delete key");
                current.remove(index);
            }
            KeyedListPatchOpKind::Move => {
                let index = current
                    .iter()
                    .position(|item| item.key == op.key)
                    .expect("move key");
                let moved = current.remove(index);
                current.insert(op.to_index.expect("move index"), moved);
            }
            KeyedListPatchOpKind::Update => {
                let index = current
                    .iter()
                    .position(|item| item.key == op.key)
                    .expect("update key");
                current[index] = item(op.key, op.html_template.expect("update html"));
            }
        }
    }
    current
}

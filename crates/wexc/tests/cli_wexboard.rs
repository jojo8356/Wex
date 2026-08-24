#[path = "support/fixtures.rs"]
mod fixtures;
#[path = "support/temp_dir.rs"]
mod temp_dir_support;

use std::{fs, process::Command};

use fixtures::fixture;
use temp_dir_support::temp_dir;

#[test]
// Quality-lint function: build_command_writes_wexboard_runtime_artifacts.
fn build_command_writes_wexboard_runtime_artifacts() {
    let fixture = fixture("WexBoard.wex");
    let out_dir = temp_dir("wexc-build-wexboard");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build")
        .arg("--out")
        .arg(&out_dir)
        .arg(&fixture)
        .output()
        .expect("run wexc build");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("WexBoard.html").is_file());
    assert!(out_dir.join("WexBoard.css").is_file());
    assert!(out_dir.join("WexBoard.wasm").is_file());
    assert!(out_dir.join("WexBoard.patch.json").is_file());
    assert!(out_dir.join("WexBoard.patchc.json").is_file());
    assert!(out_dir.join("WexBoard.runtime.json").is_file());
    assert!(out_dir.join("WexBoard.runtimec.json").is_file());
    assert!(out_dir.join("WexBoard.host.js").is_file());
    assert!(out_dir.join("report.json").is_file());

    let html = fs::read_to_string(out_dir.join("WexBoard.html")).expect("html");
    assert!(html.contains("WexBoard"));
    assert!(html.contains(r#"data-wex-repeat="keyed" data-wex-key-type="CardId""#));
    assert!(html.contains(r#"data-wex-runtime-bootstrap="true""#));

    let report = fs::read_to_string(out_dir.join("report.json")).expect("report");
    assert!(report.contains(r#""component":{"name":"WexBoard""#));
    assert!(report.contains(r#""js_dependency":[]"#));
    assert!(report.contains(r#""browser_host_adapter":"WexBoard.host.js""#));

    let patch = fs::read_to_string(out_dir.join("WexBoard.patch.json")).expect("patch");
    assert!(patch.contains(r#""key_type":"CardId""#));
    assert!(patch.contains(r#""row_input_source":"state WexBoard cards: Array<Card>""#));
    assert!(patch.contains("Map board fixtures"));
    assert!(patch.contains("Ship WexBoard slice"));
}

#[test]
// Quality-lint function: build_project_writes_wexboard_detail_routes.
fn build_project_writes_wexboard_detail_routes() {
    let config = fixture("wexboard-project.json");
    let out_dir = temp_dir("wexc-build-project-wexboard");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("build-project")
        .arg("--config")
        .arg(&config)
        .arg("--out")
        .arg(&out_dir)
        .output()
        .expect("run wexc build-project");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert!(out_dir.join("index.html").is_file());
    assert!(out_dir.join("project-report.json").is_file());

    let board = fs::read_to_string(out_dir.join("index.html")).expect("board html");
    for card_id in 1..=6 {
        assert!(out_dir
            .join(format!("cards/card-{card_id}/index.html"))
            .is_file());
        assert!(board.contains(&format!(r#"href="/cards/card-{card_id}/""#)));
    }
    for (slug, title) in [
        ("backlog", "Add task to Backlog"),
        ("ready", "Add task to Ready"),
        ("doing", "Add task to Doing"),
        ("done", "Add task to Done"),
    ] {
        assert!(out_dir
            .join(format!("tasks/new/{slug}/index.html"))
            .is_file());
        assert!(board.contains(&format!(r#"href="/tasks/new/{slug}/""#)));

        let add_page = fs::read_to_string(out_dir.join(format!("tasks/new/{slug}/index.html")))
            .expect("add task html");
        assert!(add_page.contains(title));
        assert!(add_page.contains(r#"href="/""#));
        assert!(add_page.contains(r#"name="column""#));
    }
    assert!(!board.contains(r#"aria-label="Wire filter input details""#));

    let expected_details = [
        (
            1,
            r#"aria-label="Map board fixtures details""#,
            "Create the reliable board data contract",
        ),
        (
            2,
            r#"aria-label="Draft card drawer details""#,
            "Replace shallow selected-card feedback",
        ),
        (
            3,
            r#"aria-label="Wire filter input details""#,
            "Bind the filter input through the generated runtime path",
        ),
        (
            4,
            r#"aria-label="Acceptance screenshot details""#,
            "Preserve browser evidence",
        ),
        (
            5,
            r#"aria-label="Polish board layout details""#,
            "Align column headers",
        ),
        (
            6,
            r#"aria-label="Ship WexBoard slice details""#,
            "Deliver the board as a strict Wex MVP",
        ),
    ];
    for (card_id, aria_label, context) in expected_details {
        let detail = fs::read_to_string(out_dir.join(format!("cards/card-{card_id}/index.html")))
            .expect("detail html");
        assert!(detail.contains(aria_label));
        assert!(detail.contains(context));
        assert!(detail.contains(r#"href="/""#));
    }
}

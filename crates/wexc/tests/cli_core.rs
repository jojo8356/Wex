#[path = "support/diagnostics.rs"]
mod diagnostics;
#[path = "support/fixtures.rs"]
mod fixtures;

use std::{fs, process::Command};

use diagnostics::parse_stderr_diagnostic;
use fixtures::{fixture, workspace_root};

#[test]
// Quality-lint function: reports_missing_file_as_structured_diagnostic.
fn reports_missing_file_as_structured_diagnostic() {
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("fixtures/does-not-exist.wex")
        .output()
        .expect("run wexc");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    let diagnostic_line = stderr
        .lines()
        .find(|line| line.starts_with('{'))
        .expect("diagnostic line");
    let diagnostic: serde_json::Value =
        serde_json::from_str(diagnostic_line).expect("diagnostic json");
    assert_eq!(diagnostic["schema_version"], "wex.diagnostic.v1");
    assert_eq!(diagnostic["code"], "WEX0001_FILE_NOT_FOUND");
    assert_eq!(diagnostic["severity"], "error");
    assert_eq!(diagnostic["span"], serde_json::Value::Null);
    assert_eq!(diagnostic["contract"], "Source loading");
    assert!(diagnostic["cause"].as_str().expect("cause").len() > 3);
    assert!(diagnostic["hint"].as_str().expect("hint").len() > 3);
}

#[test]
// Quality-lint function: prints_ast_for_valid_source.
fn prints_ast_for_valid_source() {
    let fixture = fixture("ProductCard.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg(&fixture)
        .output()
        .expect("run wexc");

    assert!(output.status.success());
    let stdout = String::from_utf8(output.stdout).expect("stdout utf8");
    assert!(stdout.contains("CheckedProgram"));
    assert!(stdout.contains("CheckedComponent"));
    assert!(stdout.contains("checked_exprs"));
}

#[test]
// Quality-lint function: reports_parser_error_as_structured_diagnostic.
fn reports_parser_error_as_structured_diagnostic() {
    let fixture = fixture("missing-view.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg(&fixture)
        .output()
        .expect("run wexc");

    assert!(!output.status.success());
    let diagnostic = parse_stderr_diagnostic(output.stderr);
    assert_eq!(diagnostic["schema_version"], "wex.diagnostic.v1");
    assert_eq!(diagnostic["code"], "WEX0203_MISSING_VIEW_BLOCK");
    assert_eq!(diagnostic["severity"], "error");
    assert!(diagnostic["span"]["start"].is_u64());
    assert!(diagnostic["span"]["end"].is_u64());
    assert_eq!(diagnostic["contract"], "client component body");
    assert!(diagnostic["message"]
        .as_str()
        .expect("message")
        .contains("view"));
}

#[test]
// Quality-lint function: reports_checker_error_as_structured_diagnostic.
fn reports_checker_error_as_structured_diagnostic() {
    let fixture = fixture("unknown-field.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg(&fixture)
        .output()
        .expect("run wexc");

    assert!(!output.status.success());
    let diagnostic = parse_stderr_diagnostic(output.stderr);
    assert_eq!(diagnostic["schema_version"], "wex.diagnostic.v1");
    assert_eq!(diagnostic["code"], "WEX0302_UNKNOWN_FIELD");
    assert_eq!(diagnostic["severity"], "error");
    assert!(diagnostic["span"]["start"].is_u64());
    assert!(diagnostic["span"]["end"].is_u64());
    assert!(diagnostic["cause"]
        .as_str()
        .expect("cause")
        .contains("Product"));
}

#[test]
// Quality-lint function: miette_stays_deferred_from_workspace_dependencies.
fn miette_stays_deferred_from_workspace_dependencies() {
    let lockfile = fs::read_to_string(workspace_root().join("Cargo.lock")).expect("Cargo.lock");

    assert!(
        !lockfile.contains("\nname = \"miette\"\n"),
        "miette must stay deferred until Wex diagnostic JSON v1 is stable"
    );
}

#[test]
// Quality-lint function: rejects_unknown_token.
fn rejects_unknown_token() {
    let fixture = fixture("unknown-token.wex");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg(&fixture)
        .output()
        .expect("run wexc");

    assert!(!output.status.success());
    let stderr = String::from_utf8(output.stderr).expect("stderr utf8");
    assert!(stderr.contains("WEX0101_UNKNOWN_TOKEN"));
    assert!(stderr.contains("Lexical grammar"));
}

#[test]
// Quality-lint function: fixtures_exist.
fn fixtures_exist() {
    assert!(fs::metadata(fixture("ProductCard.wex")).is_ok());
    assert!(fs::metadata(fixture("unknown-token.wex")).is_ok());
    assert!(fs::metadata(fixture("missing-view.wex")).is_ok());
    assert!(fs::metadata(fixture("unknown-field.wex")).is_ok());
    assert!(fs::metadata(fixture("dangerous-href.wex")).is_ok());
    assert!(fs::metadata(fixture("icon-button-no-name.wex")).is_ok());
}

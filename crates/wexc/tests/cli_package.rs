#[path = "support/temp_dir.rs"]
mod temp_dir_support;

use std::{fs, process::Command};

use temp_dir_support::temp_dir;

#[test]
// Quality-lint function: package_init_writes_wex_manifest_with_default_build_script.
fn package_init_writes_wex_manifest_with_default_build_script() {
    let dir = temp_dir("wexc-package-init");
    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("init")
        .arg("--name")
        .arg("demo-app")
        .current_dir(&dir)
        .output()
        .expect("run wexc init");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let manifest = fs::read_to_string(dir.join("wex.json")).expect("manifest");
    assert!(manifest.contains(r#""schema_version": "wex.package.v1""#));
    assert!(manifest.contains(r#""name": "demo-app""#));
    assert!(
        manifest.contains(r#""build": "wexc build-project --config wex-project.json --out dist""#)
    );
    assert!(manifest.contains(r#""serve": "wexc serve --dir dist""#));
}

#[test]
// Quality-lint function: package_add_install_writes_lockfile_store_and_strict_dependency_projection.
fn package_add_install_writes_lockfile_store_and_strict_dependency_projection() {
    let dir = temp_dir("wexc-package-add-install");
    fs::write(
        dir.join("wex.json"),
        r#"{
  "schema_version": "wex.package.v1",
  "name": "demo-app",
  "version": "0.1.0",
  "dependencies": {},
  "devDependencies": {},
  "scripts": {}
}
"#,
    )
    .expect("manifest");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("add")
        .arg("ui-kit@1.2.3")
        .current_dir(&dir)
        .output()
        .expect("run wexc add");

    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let manifest = fs::read_to_string(dir.join("wex.json")).expect("manifest");
    let manifest_json: serde_json::Value = serde_json::from_str(&manifest).expect("manifest json");
    assert_eq!(
        manifest_json["dependencies"]["ui-kit"],
        serde_json::Value::String("1.2.3".to_string())
    );
    let lock = fs::read_to_string(dir.join("wex.lock.json")).expect("lockfile");
    let lock_json: serde_json::Value = serde_json::from_str(&lock).expect("lockfile json");
    assert_eq!(lock_json["schema_version"], "wex.lock.v1");
    assert_eq!(
        lock_json["packages"][0]["source"],
        "registry+wex://ui-kit/1.2.3"
    );
    assert!(lock_json["packages"][0]["integrity"]
        .as_str()
        .expect("integrity string")
        .starts_with("wex-hash-"));
    assert!(dir
        .join(".wex/store/ui-kit@1.2.3/wex-package.json")
        .is_file());
    assert!(dir.join(".wex/deps/ui-kit.json").is_file());

    let frozen = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("install")
        .arg("--frozen-lockfile")
        .current_dir(&dir)
        .output()
        .expect("run wexc install --frozen-lockfile");
    assert!(
        frozen.status.success(),
        "{}",
        String::from_utf8_lossy(&frozen.stderr)
    );
}

#[test]
// Quality-lint function: package_install_frozen_lockfile_rejects_manifest_drift.
fn package_install_frozen_lockfile_rejects_manifest_drift() {
    let dir = temp_dir("wexc-package-frozen-lockfile");
    fs::write(
        dir.join("wex.json"),
        r#"{
  "schema_version": "wex.package.v1",
  "name": "demo-app",
  "version": "0.1.0",
  "dependencies": { "ui-kit": "1.2.3" },
  "devDependencies": {},
  "scripts": {}
}
"#,
    )
    .expect("manifest");
    let install = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("install")
        .current_dir(&dir)
        .output()
        .expect("run wexc install");
    assert!(install.status.success());
    fs::write(
        dir.join("wex.json"),
        r#"{
  "schema_version": "wex.package.v1",
  "name": "demo-app",
  "version": "0.1.0",
  "dependencies": { "ui-kit": "2.0.0" },
  "devDependencies": {},
  "scripts": {}
}
"#,
    )
    .expect("manifest drift");

    let frozen = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("install")
        .arg("--frozen-lockfile")
        .current_dir(&dir)
        .output()
        .expect("run wexc install --frozen-lockfile");

    assert!(!frozen.status.success());
    let stderr = String::from_utf8_lossy(&frozen.stderr);
    assert!(stderr.contains("lockfile would change"));
}

#[test]
// Quality-lint function: package_run_executes_custom_script_with_args_and_direct_alias.
fn package_run_executes_custom_script_with_args_and_direct_alias() {
    let dir = temp_dir("wexc-package-run");
    fs::write(
        dir.join("wex.json"),
        r#"{
  "schema_version": "wex.package.v1",
  "name": "demo-app",
  "version": "0.1.0",
  "dependencies": {},
  "devDependencies": {},
  "scripts": {
    "echo-arg": "printf '%s' \"$1\" > script-output.txt",
    "shortcut": "printf shortcut > shortcut-output.txt"
  }
}
"#,
    )
    .expect("manifest");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("run")
        .arg("echo-arg")
        .arg("--")
        .arg("hello-wex")
        .current_dir(&dir)
        .output()
        .expect("run wexc run");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(
        fs::read_to_string(dir.join("script-output.txt")).expect("script output"),
        "hello-wex"
    );

    let alias = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("shortcut")
        .current_dir(&dir)
        .output()
        .expect("run wexc shortcut");
    assert!(
        alias.status.success(),
        "{}",
        String::from_utf8_lossy(&alias.stderr)
    );
    assert_eq!(
        fs::read_to_string(dir.join("shortcut-output.txt")).expect("shortcut output"),
        "shortcut"
    );
}

#[test]
// Quality-lint function: package_init_rejects_existing_manifest_and_unknown_args.
fn package_init_rejects_existing_manifest_and_unknown_args() {
    let existing_dir = temp_dir("wexc-package-init-existing");
    fs::write(
        existing_dir.join("wex.json"),
        r#"{
  "schema_version": "wex.package.v1",
  "name": "existing-app",
  "version": "0.1.0"
}
"#,
    )
    .expect("manifest");

    let existing = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("init")
        .current_dir(&existing_dir)
        .output()
        .expect("run wexc init existing");
    assert!(!existing.status.success());
    assert!(String::from_utf8_lossy(&existing.stderr).contains("already exists"));

    let invalid_dir = temp_dir("wexc-package-init-invalid-args");
    let invalid = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("init")
        .arg("--unknown")
        .current_dir(&invalid_dir)
        .output()
        .expect("run wexc init invalid args");
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("Usage: wexc init"));
}

#[test]
// Quality-lint function: package_add_dev_dependency_moves_existing_runtime_dependency.
fn package_add_dev_dependency_moves_existing_runtime_dependency() {
    let dir = temp_dir("wexc-package-add-dev-move");
    fs::write(
        dir.join("wex.json"),
        r#"{
  "schema_version": "wex.package.v1",
  "name": "demo-app",
  "version": "0.1.0",
  "dependencies": { "ui-kit": "1.2.3" },
  "devDependencies": {},
  "scripts": {}
}
"#,
    )
    .expect("manifest");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("add")
        .arg("--dev")
        .arg("ui-kit@2.0.0")
        .current_dir(&dir)
        .output()
        .expect("run wexc add --dev");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let manifest = fs::read_to_string(dir.join("wex.json")).expect("manifest");
    let manifest_json: serde_json::Value = serde_json::from_str(&manifest).expect("manifest json");
    assert!(manifest_json["dependencies"]
        .as_object()
        .expect("dependencies object")
        .get("ui-kit")
        .is_none());
    assert_eq!(manifest_json["devDependencies"]["ui-kit"], "2.0.0");

    let invalid = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("add")
        .arg("bad-spec")
        .current_dir(&dir)
        .output()
        .expect("run wexc add invalid");
    assert!(!invalid.status.success());
    assert!(String::from_utf8_lossy(&invalid.stderr).contains("Expected `<package>@<version>`"));
}

#[test]
// Quality-lint function: package_install_finds_parent_manifest_from_nested_directory.
fn package_install_finds_parent_manifest_from_nested_directory() {
    let dir = temp_dir("wexc-package-install-nested");
    fs::create_dir_all(dir.join("packages/app")).expect("nested dir");
    fs::write(
        dir.join("wex.json"),
        r#"{
  "schema_version": "wex.package.v1",
  "name": "demo-app",
  "version": "0.1.0",
  "dependencies": { "ui-kit": "1.2.3" },
  "devDependencies": { "test-kit": "0.4.0" },
  "scripts": {}
}
"#,
    )
    .expect("manifest");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("install")
        .current_dir(dir.join("packages/app"))
        .output()
        .expect("run wexc install nested");
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );

    let lock = fs::read_to_string(dir.join("wex.lock.json")).expect("lockfile");
    let lock_json: serde_json::Value = serde_json::from_str(&lock).expect("lockfile json");
    let package_names = lock_json["packages"]
        .as_array()
        .expect("packages array")
        .iter()
        .map(|package| package["name"].as_str().expect("package name"))
        .collect::<Vec<_>>();
    assert_eq!(package_names, vec!["test-kit", "ui-kit"]);
    assert!(dir.join(".wex/deps/ui-kit.json").is_file());
    assert!(dir.join(".wex/deps/test-kit.json").is_file());
}

#[test]
// Quality-lint function: package_run_lists_scripts_and_rejects_unknown_script.
fn package_run_lists_scripts_and_rejects_unknown_script() {
    let dir = temp_dir("wexc-package-run-list");
    fs::write(
        dir.join("wex.json"),
        r#"{
  "schema_version": "wex.package.v1",
  "name": "demo-app",
  "version": "0.1.0",
  "dependencies": {},
  "devDependencies": {},
  "scripts": {
    "build": "printf build > build-output.txt",
    "test": "printf test > test-output.txt"
  }
}
"#,
    )
    .expect("manifest");

    let list = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("run")
        .current_dir(&dir)
        .output()
        .expect("run wexc run list");
    assert!(
        list.status.success(),
        "{}",
        String::from_utf8_lossy(&list.stderr)
    );
    let stdout = String::from_utf8_lossy(&list.stdout);
    assert!(stdout.contains("build"));
    assert!(stdout.contains("test"));

    let unknown = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("run")
        .arg("missing")
        .current_dir(&dir)
        .output()
        .expect("run wexc run unknown");
    assert!(!unknown.status.success());
    assert!(String::from_utf8_lossy(&unknown.stderr).contains("is not defined"));
}

#[test]
// Quality-lint function: package_commands_reject_invalid_typed_manifest_schema.
fn package_commands_reject_invalid_typed_manifest_schema() {
    let dir = temp_dir("wexc-package-invalid-schema");
    fs::write(
        dir.join("wex.json"),
        r#"{
  "schema_version": "wex.package.v0",
  "name": "demo-app",
  "version": "0.1.0",
  "dependencies": {},
  "devDependencies": {},
  "scripts": {}
}
"#,
    )
    .expect("manifest");

    let output = Command::new(env!("CARGO_BIN_EXE_wexc"))
        .arg("install")
        .current_dir(&dir)
        .output()
        .expect("run wexc install invalid schema");
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("is not supported"));
}

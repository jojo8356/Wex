# 24-1 — Serde Typed Wexc Package JSON

Date: 2026-08-06

## Scope

Replace the homemade JSON parsing/serialization used by the `wexc` package manager surface with typed `serde` models.

Included:
- `wex.json` manifest model.
- `wex.lock.json` lockfile model.
- `.wex/store/*/wex-package.json` locked package serialization.
- `.wex/deps/*.json` dependency projection serialization.

Excluded:
- Compiler artifact JSON emitters such as reports, patch plans, runtime adapters, and benchmark outputs.
- CLI argument parsing. That remains a separate `clap` trial.

## Implementation

- Added `serde` with the `derive` feature to `crates/wexc`.
- Added typed `Serialize`/`Deserialize` models:
  - `WexPackageManifest`
  - `LockedPackage`
  - `WexLockFile`
- Replaced manual manifest parsing helpers with `serde_json::from_str`.
- Replaced manual package JSON emitters with `serde_json::to_string` / `serde_json::to_string_pretty`.
- Kept Wex-specific validation after deserialization:
  - schema version must be `wex.package.v1`
  - package name validity
  - version validity
  - no empty dependency, devDependency, or script values
- Updated package tests to validate JSON structurally instead of asserting compact formatting.

## Files

- `crates/wexc/Cargo.toml`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `Cargo.lock`

## Verification

Passed:

```bash
cargo fmt
cargo check -p wexc
cargo test -p wexc --test cli package_
cargo test -p wexc --test cli build_project_file_system_routing
cargo test -p wexc --test cli build_project_next_convention_maps_page_files_to_parent_routes
cargo test -p wexc --test cli build_project_config_writes_multiple_complete_route_pages
cargo test -p wex_compiler --test report --test benchmark --test emit_html --test patch_plan
cargo test --workspace
```

## Result

Adopted for the package manager JSON surface.

This reduces custom serializer/parser code in `wexc` without adding any JavaScript dependency and without changing the Wex compiler/runtime architecture.

## Remaining

Next safe refactor trial: use `clap` for package-manager commands only, starting with `init`, `add`, `install`, and `run`.

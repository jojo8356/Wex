# Story 23-1: Wex Package Manifest and Init Command

Implemented `wexc init [--name <name>]` and `wex.json`.

## Files

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli package_init_writes_wex_manifest_with_default_build_script`

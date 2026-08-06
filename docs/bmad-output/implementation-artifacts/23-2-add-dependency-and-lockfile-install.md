# Story 23-2: Add Dependency and Lockfile Install

Implemented dependency mutation and lockfile install.

## Files

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli package_add_install_writes_lockfile_store_and_strict_dependency_projection`

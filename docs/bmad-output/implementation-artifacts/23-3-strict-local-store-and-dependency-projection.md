# Story 23-3: Strict Local Store and Dependency Projection

Implemented `.wex/store` and `.wex/deps` projection.

## Files

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli package_add_install_writes_lockfile_store_and_strict_dependency_projection`

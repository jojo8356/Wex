# Story 23-5: Frozen Lockfile CI Gate

Implemented `wexc install --frozen-lockfile`.

## Files

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli package_install_frozen_lockfile_rejects_manifest_drift`

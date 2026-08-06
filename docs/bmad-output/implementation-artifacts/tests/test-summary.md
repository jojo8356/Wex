# Test Automation Summary

Date: 2026-08-06

## Generated Tests

### API Tests
- [ ] Aucun endpoint API applicable.

### E2E Tests
- [x] `crates/wexc/tests/cli.rs` - `package_init_rejects_existing_manifest_and_unknown_args`
- [x] `crates/wexc/tests/cli.rs` - `package_add_dev_dependency_moves_existing_runtime_dependency`
- [x] `crates/wexc/tests/cli.rs` - `package_install_finds_parent_manifest_from_nested_directory`
- [x] `crates/wexc/tests/cli.rs` - `package_run_lists_scripts_and_rejects_unknown_script`
- [x] `crates/wexc/tests/cli.rs` - `package_commands_reject_invalid_typed_manifest_schema`

## Coverage

- `wexc init`: manifest creation already covered, duplicate manifest rejection, unknown argument rejection.
- `wexc add`: runtime dependency path already covered, `--dev` path, dependency move semantics, invalid package spec rejection.
- `wexc install`: lockfile/store/projection already covered, frozen lockfile drift rejection, parent manifest discovery from nested directories.
- `wexc run`: script execution already covered, direct alias already covered, script listing, unknown script rejection.
- Typed package manifest parsing: unsupported `schema_version` rejection.

## Verification

Passed:

```bash
cargo fmt
cargo test -p wexc --test cli package_
cargo test --workspace
```

## Next Steps

- Use this test set as the safety net for the scoped `clap` trial on `init`, `add`, `install`, and `run`.
- Keep the first `clap` migration limited to package commands; do not touch compiler/runtime command behavior in the same change.

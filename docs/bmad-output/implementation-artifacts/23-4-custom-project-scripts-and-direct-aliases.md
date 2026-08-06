# Story 23-4: Custom Project Scripts and Direct Aliases

Implemented `wexc run` and direct script alias fallback.

## Files

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli package_run_executes_custom_script_with_args_and_direct_alias`

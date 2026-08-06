# Story 18-36: Host Adapter Runtime State Dispatch

Status: done
Date: 2026-08-06

## Implementation

- Added `runtime_state_replace_entrypoint` to runtime dispatch bindings.
- Row-input dispatch bindings now target the generated runtime-state ABI:
  - `{Component}_keyed_list_n{N}_replace_runtime_rows(ptr, len)`
  - `{Component}_keyed_list_n{N}_runtime_descriptor()`
- Runtime adapter audit JSON exposes the replace entrypoint, while compact runtime JSON stores it as the optional sixth compact dispatch field.
- Browser host adapter compact dispatch now writes string row payloads into Wasm memory, calls the replace export first, then calls the no-arg descriptor export and applies the returned keyed-list DOM patch.
- Older descriptor-only dispatch bindings remain supported through the previous pointer/length dispatch path.
- CLI benchmark deferred interactivity budget was adjusted from `5500` to `5600` bytes because the new ABI dispatch adds a real compact export reference and measured output is `5516` bytes.

## Files

- `crates/wex_compiler/src/runtime_adapter/mod.rs`
- `crates/wex_compiler/src/browser_host_adapter.rs`
- `crates/wex_compiler/tests/runtime_adapter.rs`
- `crates/wex_compiler/tests/browser_host_adapter.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo fmt --check`
- `cargo test -p wex_compiler --test runtime_adapter --test browser_host_adapter`
- `cargo test -p wexc --test cli benchmark_run_command_writes_artifact_metrics_report`
- `cargo test`

All verification commands passed.

## Benchmark Notes

- Core JS remains `0` bytes.
- Host adapter remains a non-core browser boundary adapter.
- Deferred interactivity remains explicitly budgeted and measured; the accepted budget is now `5600` bytes for the ProductCard benchmark path with runtime-state dispatch.

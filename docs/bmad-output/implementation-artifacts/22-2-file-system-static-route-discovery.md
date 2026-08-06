# Story 22-2: File-system Static Route Discovery

Implemented deterministic `.wex` route discovery from `routing.routesDir`.

## Files

- `crates/wexc/src/main.rs`
- `_bmad-output/implementation-artifacts/spec-22-2-file-system-static-route-discovery.md`

## Verification

- `cargo test -p wexc --test cli build_project_file_system_routing_discovers_nested_index_and_groups`

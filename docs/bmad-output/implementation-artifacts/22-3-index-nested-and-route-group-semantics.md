# Story 22-3: Index, Nested and Route Group Semantics

Implemented index route names, nested folder segments, route groups and dot-delimited static segments.

## Files

- `crates/wexc/src/main.rs`
- `_bmad-output/implementation-artifacts/spec-22-3-index-nested-and-route-group-semantics.md`

## Verification

- `cargo test -p wexc --test cli build_project_file_system_routing_discovers_nested_index_and_groups`

# 25-5 — Runtime Rust Schema Boundary

## Status

Done.

## User Value

Wex can validate strongly without adding JS runtime cost.

## Acceptance Criteria

- Compile-time fixture validation has zero browser transfer cost. Delivered through Rust compiler checks and `wex.schema-boundary.v1` declaring `wasm_required_by_default: false`.
- Generated Rust runtime owns any future runtime validation checks. Delivered through `runtime_owner: "rust_wasm"` at plan, schema and check levels.
- JS host adapter never becomes the source of truth for schema validation. Delivered through `js_validation_core: false` and CLI/compiler regression tests.

## Implementation Notes

Schema metadata now flows through a compact Rust-owned boundary plan only when runtime validation is explicitly requested by future features.

Implemented:

- Added `crates/wex_compiler/src/schema_boundary.rs`.
- Added `plan_schema_boundary` and `emit_schema_boundary_plan_json`.
- Added `wexc inspect --emit schema-boundary`.
- Added stable schema IDs and check IDs derived from canonical name graph order.
- Added `diagnostic_contract` fields: `stable_schema_ids`, `stable_check_ids`, `schema_paths`, `structured_issues`.
- Kept `miette` deferred until Wex diagnostic JSON v1 and schema boundary diagnostics are stable.

Example:

```bash
wexc inspect --emit schema-boundary input.wex
```

Key invariant:

```json
{
  "schema_version": "wex.schema-boundary.v1",
  "runtime_owner": "rust_wasm",
  "compile_time_fixture_validation": true,
  "js_validation_core": false,
  "wasm_required_by_default": false,
  "activation": "explicit_runtime_boundary_only"
}
```

Validation:

- `cargo test --workspace` passed on 2026-08-06.

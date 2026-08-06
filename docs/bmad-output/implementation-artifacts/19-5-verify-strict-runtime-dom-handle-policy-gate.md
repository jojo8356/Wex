# Story 19-5: Verify Strict Runtime DOM Handle Policy Gate

Status: done
Date: 2026-08-06

## Implementation

- `wexc verify --strict` now validates audit runtime adapter DOM handle policies.
- Audit runtime adapter policy must include at least one handle with:
  - non-empty `handle_id`;
  - numeric `render_node_id`;
  - `browser_surface: "Element"`;
  - `owner: "ComponentInstance"`;
  - `lifetime: "component"`;
  - `opaque: true`;
  - `exported: false`;
  - `cleanup_binding: "component.unmount"`.
- `wexc verify --strict` now validates compact runtime adapter `h` policies.
- Compact policy must include at least one `[handle_id, render_node_id]` entry.
- Added strict negative tests for missing audit and compact DOM handle policies.

## Files

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo fmt`
- `cargo test -p wexc --test cli dom_handle_policy`
- `cargo test -p wexc --test cli`
- `cargo test`

All verification commands passed.

## Design Notes

- Static builds without runtime adapter artifacts remain unaffected.
- Interactive builds now fail strict verification if the runtime DOM/memory policy proof is removed after build.

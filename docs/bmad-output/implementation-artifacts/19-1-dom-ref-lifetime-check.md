# Story 19-1: DOM Ref Lifetime Check

Status: done
Date: 2026-08-06

## Implementation

- Added `WEX0404_DOM_REF_ESCAPES_LIFETIME`.
- Added `Diagnostic::dom_ref_escapes_lifetime`.
- The checker now rejects direct DOM ref attributes before generic attribute checking:
  - `ref`
  - `dom-ref`
- The diagnostic explains that DOM handles must remain opaque, compiler-generated and component-owned.

## Files

- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/check/mod.rs`
- `crates/wex_compiler/tests/check.rs`
- `_bmad-output/implementation-artifacts/spec-19-1-dom-ref-lifetime-check.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Verification

- `cargo fmt --check`
- `cargo test -p wex_compiler --test check dom_ref`
- `cargo test -p wex_compiler --test check`
- `cargo test`

All verification commands passed.

## Design Notes

- This does not introduce a DOM ref syntax yet. It prevents accidental JSX-style refs from entering the core language before Wex has a typed opaque handle model.
- `data-*` and `aria-*` attributes remain normal HTML attributes; only direct Wex/JSX-like DOM ref escape surfaces are blocked.

# 16-5 — AST JSON Inspect

Status: done
Date: 2026-08-05

## Intent

Make the parser output inspectable as a stable machine-readable artifact instead of relying on Rust `Debug` formatting.

## Scope

- Added `emit_ast_json` for the parsed AST.
- Wired `wexc inspect --emit ast` to print stable JSON.
- Covered type declarations, imports, client components, params, view nodes, attribute value kinds, inline style, Tailwind class sets, and scoped style summaries.
- Added parser and CLI tests that reject debug dumps as the public inspect format.

## Acceptance Criteria

- `wexc inspect --emit ast fixtures/ProductCard.wex` emits JSON with top-level AST items.
- The JSON contains component, view, inline style, Tailwind, and scoped CSS structure.
- The CLI output does not expose `Program { ... }` debug formatting.
- Parser and CLI regression tests pass.

## Code Map

- `crates/wex_compiler/src/ast/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `crates/wex_compiler/tests/parser.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wex_compiler --test parser`
- `cargo test -p wexc --test cli`

## Remaining Work

- Move strict artifact parsing from string scanning toward a shared JSON parser once artifact schemas stabilize.
- Add golden inspect snapshots for all passes when the language grammar stops moving quickly.

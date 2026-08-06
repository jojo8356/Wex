---
title: 'Epic 9: Local imports and component selection'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/planning-artifacts/prds/prd-Wex-2026-08-05/prd.md
  - _bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md
  - _bmad-output/implementation-artifacts/8-1-performance-reporting-and-size-gates.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Wex can compile one source file well, but it still behaves like a single-demo compiler because local imports and explicit component selection are missing.

**Approach:** Add top-level local `.wex` imports to the AST/parser and make `wexc build` recursively merge imported items while allowing `--component <Name>` to choose the build target.

## Boundaries & Constraints

**Always:** Imports are local file paths only. Imported files must be parsed and checked through the same compiler pipeline. Type declarations from imports participate in type checking. The default build target stays the first component from the entry file.

**Ask First:** Only ask before adding package resolution, URL imports, npm-style aliases, or project config.

**Never:** Do not evaluate imported code differently. Do not introduce JS/module runtime semantics. Do not silently choose an imported component as the default target before entry components.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| IMPORT_TYPES | entry imports `./types.wex` and uses imported type | build succeeds | N/A |
| SELECT_COMPONENT | file contains two components and `--component MiniCard` | outputs are named `MiniCard.*` | N/A |
| MISSING_IMPORT | imported file path does not exist | build fails | file-not-found diagnostic / non-zero CLI |
| MISSING_COMPONENT | `--component Missing` | build fails | clear non-zero CLI error |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/ast/mod.rs` -- add top-level `ImportDecl`.
- `crates/wex_compiler/src/syntax/token.rs` and `lexer.rs` -- add `import` keyword.
- `crates/wex_compiler/src/syntax/parser.rs` -- parse import declarations.
- `crates/wex_compiler/src/hir/mod.rs` -- ignore import items after the CLI has merged programs.
- `crates/wexc/src/main.rs` -- recursive local import loading and component selection.
- `crates/wexc/tests/cli.rs` -- CLI import and `--component` coverage.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/ast/mod.rs` -- model import declarations -- preserve syntax in parsed program.
- [x] `crates/wex_compiler/src/syntax/*` -- lex and parse `import "./file.wex"` -- make imports first-class top-level items.
- [x] `crates/wex_compiler/src/hir/mod.rs` -- tolerate `Item::Import` -- keep semantic pipeline stable.
- [x] `crates/wexc/src/main.rs` -- resolve local imports recursively and support `--component` -- make multi-file/multi-component build usable.
- [x] `crates/wexc/tests/cli.rs` and fixtures -- test imported types, selected component, missing import, missing component -- prevent CLI regressions.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` and story docs -- track Epic 9 in BMAD.

**Acceptance Criteria:**
- Given an entry file imports a local types file, when `wexc build` runs, then the imported type is available during checking.
- Given a file has two buildable components, when `--component MiniCard` is passed, then `MiniCard.html`, `MiniCard.css`, `MiniCard.wasm`, bindings and report are written.
- Given an import path is missing, when `wexc build` runs, then it exits non-zero.
- Given `--component Missing` is passed, when build resolves components, then it exits non-zero with a component-specific error.

## Verification

**Commands:**
- `cargo fmt --check` -- passed.
- `cargo check` -- passed.
- `cargo test -p wexc --test cli` -- passed.
- `cargo test` -- passed.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wexc --test cli build_command_resolves_local_imported_types` rouge initial: import path gardait les guillemets du token string.
- `cargo test -p wexc --test cli`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Added top-level `import "./file.wex"` to AST, lexer and parser.
- HIR ignores import items because CLI merges imported programs before semantic checks.
- `wexc build` resolves local imports recursively, skips already loaded files, and keeps entry-file components before imported components for default build target selection.
- `wexc build --out <dir> --component <Name> <file.wex>` selects a named component.
- CLI tests cover imported types, component selection, missing import and missing component.

### File List

- `crates/wex_compiler/src/ast/mod.rs`
- `crates/wex_compiler/src/syntax/token.rs`
- `crates/wex_compiler/src/syntax/lexer.rs`
- `crates/wex_compiler/src/syntax/parser.rs`
- `crates/wex_compiler/src/hir/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `fixtures/shared-types.wex`
- `fixtures/ImportedProductCard.wex`
- `fixtures/MultiComponent.wex`
- `fixtures/MissingImport.wex`
- `_bmad-output/implementation-artifacts/spec-epic-9-local-imports-and-component-selection.md`
- `_bmad-output/implementation-artifacts/9-1-local-imports-and-component-selection.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- Imports stay local and compile through the same parser/checker pipeline.
- Default component selection remains entry-first, so imported components do not unexpectedly become the target.
- This does not yet implement component invocation inside `view`; it makes multi-file type/component compilation and target selection possible.

## Change Log

- 2026-08-05: Epic 9 spec created, implemented, reviewed and passed to `done`.

## Suggested Review Order

**Syntax And AST**

- Import is now a first-class top-level item.
  [`ast.rs:11`](../../crates/wex_compiler/src/ast/mod.rs#L11)

- Parser accepts `import "./file.wex"` and strips string quotes.
  [`parser.rs:61`](../../crates/wex_compiler/src/syntax/parser.rs#L61)

**Build Orchestration**

- Build loads merged entry/import program before HIR/check/lower.
  [`main.rs:79`](../../crates/wexc/src/main.rs#L79)

- Recursive loader resolves imports relative to importing file.
  [`main.rs:201`](../../crates/wexc/src/main.rs#L201)

- Component selector chooses explicit target or entry-first default.
  [`main.rs:272`](../../crates/wexc/src/main.rs#L272)

**Tests**

- CLI tests cover imported types and selected component output.
  [`cli.rs:140`](../../crates/wexc/tests/cli.rs#L140)

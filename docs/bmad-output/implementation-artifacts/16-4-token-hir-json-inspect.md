---
title: '16-4 Token and HIR JSON inspect'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
source_research:
  - _bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md
---

# 16-4: Token and HIR JSON Inspect

## Intent

Continuer la stabilisation de `wexc inspect` en remplaçant les dumps Debug Rust par des formats JSON exploitables par CI, agents IA et tooling.

## Scope Implémenté

- Ajout `emit_tokens_json`.
- Ajout `emit_hir_json`.
- Export public depuis `wex_compiler`.
- `wexc inspect --emit tokens` sort maintenant du JSON.
- `wexc inspect --emit hir` sort maintenant du JSON.
- Le JSON tokens inclut `kind`, `lexeme`, `span_start`, `span_end`.
- Le JSON HIR inclut types, fields, components, params, handlers, style scoped flag et view tree canonique.

## Acceptance Criteria

**Given** `ProductCard.wex`  
**When** `wexc inspect --emit tokens` est lancé  
**Then** la sortie contient une liste `tokens` JSON et ne contient plus `Token {`.

**Given** `ProductCard.wex`  
**When** `wexc inspect --emit hir` est lancé  
**Then** la sortie contient `types`, `components`, `view` et des nodes `element` en JSON, sans `HirProgram`.

## Code Map

- `crates/wex_compiler/src/syntax/token.rs` -- serializer JSON tokens.
- `crates/wex_compiler/src/syntax/mod.rs` -- export syntax interne.
- `crates/wex_compiler/src/hir/mod.rs` -- serializer JSON HIR.
- `crates/wex_compiler/src/lib.rs` -- exports publics.
- `crates/wexc/src/main.rs` -- branchement `inspect`.
- `crates/wex_compiler/tests/lexer.rs` -- test JSON tokens.
- `crates/wex_compiler/tests/hir.rs` -- test JSON HIR.
- `crates/wexc/tests/cli.rs` -- tests CLI inspect tokens/HIR.

## Verification

- `cargo test -p wex_compiler --test lexer --test hir` -- passed.
- `cargo test -p wexc --test cli` -- passed.

## Remaining Work

- `inspect --emit ast` reste encore un dump Debug Rust.
- Le verifier utilise encore des checks string/schema-aware; un parser JSON partagé reste à faire.
- Le benchmark runtime/loading navigateur réel reste à faire.

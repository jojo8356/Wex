---
baseline_commit: NO_VCS
---

# Story 6.5: CI gate unsupported feature ou fallback explicite

Status: done

## Story

As a mainteneur Wex,
I want la policy du rapport refuse les features non supportées ou JS implicites,
so that le core reste Wasm-first et sans dépendance JavaScript masquée.

## Acceptance Criteria

1. **Given** une feature utilise `unsupported`  
   **When** `validate_report_policy(...)` s'exécute  
   **Then** la policy échoue avec `unsupported strategy`.

2. **Given** une feature core utilise `optional_javascript`  
   **When** `validate_report_policy(...)` s'exécute  
   **Then** la policy échoue avec `optional_javascript`.

3. **Given** une feature utilise une stratégie non-JS approuvée  
   **When** `validate_report_policy(...)` s'exécute  
   **Then** la policy peut passer.

## Requirements

- AD-19: zéro JS core gate.
- AD-21: CI policy gates.
- AD-30: fallback déclaratif par feature, sans JS implicite.

## Tasks / Subtasks

- [x] Ajouter l'allowlist de stratégies report dans `capabilities`.
- [x] Rejeter `optional_javascript` dans le chemin core.
- [x] Rejeter toute stratégie inconnue ou `unsupported`.
- [x] Ajouter tests e2e rouges/verts pour les erreurs de policy.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test e2e_product_card`
- `cargo test`

### Completion Notes List

- Stratégies core acceptées: `native_html`, `native_css`, `wasm`, `rust_runtime`, `wasm+web_api_binding`, `adapter`, `rejected`.
- `optional_javascript` reste hors core et échoue explicitement dans la policy MVP.

### File List

- `crates/wex_compiler/src/capabilities/mod.rs`
- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/tests/e2e_product_card.rs`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

## Change Log

- 2026-08-05: Story créée, implémentée et passée en `done`.

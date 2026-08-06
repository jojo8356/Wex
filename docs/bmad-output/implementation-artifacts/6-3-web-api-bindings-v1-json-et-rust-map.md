---
baseline_commit: NO_VCS
---

# Story 6.3: Web API bindings v1 JSON et Rust map

Status: done

## Story

As a développeur Wex,
I want une table Web API bindings versionnée,
so that la frontière navigateur reste minimale, visible et bloquante en cas de croissance non approuvée.

## Acceptance Criteria

1. **Given** les bindings MVP sont inspectés  
   **When** `web_api_bindings_v1_json()` est appelé  
   **Then** le JSON expose `web_api_bindings.v1` et les bindings autorisés.

2. **Given** un rapport référence un binding hors table  
   **When** `validate_report_policy(...)` s'exécute  
   **Then** la policy échoue avec une erreur mentionnant `web_api_bindings.v1`.

## Requirements

- AD-11: DOM/events sont une frontière hôte, pas une dépendance JS applicative.
- AD-27: tout binding hors allowlist échoue.
- AD-29: unsupported = alternative native, binding approuvé ou diagnostic bloquant.

## Tasks / Subtasks

- [x] Ajouter `web_api_bindings.v1` dans `capabilities`.
- [x] Ajouter le helper Rust `is_web_api_binding_supported`.
- [x] Brancher `validate_report_policy` sur la table.
- [x] Tester un binding inconnu dans le rapport.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test capabilities`
- `cargo test -p wex_compiler --test e2e_product_card`
- `cargo test`

### Completion Notes List

- Bindings MVP supportés: `click.event`, `listener.attach`, `listener.detach`, `dom.handle`, `component.unmount`.
- Les bindings restent approuvés par architecture et présents dans la table versionnée.

### File List

- `crates/wex_compiler/src/capabilities/mod.rs`
- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/tests/capabilities.rs`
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

---
baseline_commit: NO_VCS
---

# Story 7.1: CLI CI report policy gates

Status: done

## Story

As a mainteneur Wex,
I want `wexc build` applique les gates de policy avant de déclarer un build réussi,
so that la preuve zéro JS core, les bindings approuvés et le Wasm interactif soient vérifiés comme un contrat CI.

## Acceptance Criteria

1. **Given** `ProductCard.wex` est valide  
   **When** `wexc build --out <dir> fixtures/ProductCard.wex` s'exécute  
   **Then** HTML, CSS, Wasm, bindings et `report.json` sont écrits.

2. **Given** un rapport interactif n'a pas d'artefact Wasm écrit  
   **When** `validate_build_artifact_policy(...)` s'exécute  
   **Then** la policy échoue avec un message spécifique au Wasm.

3. **Given** une fixture viole une règle sécurité  
   **When** `wexc build` s'exécute  
   **Then** le process sort en erreur et aucun `report.json` final n'est écrit.

## Requirements

- AD-19: zéro JS core gate.
- AD-21: CI policy gates.
- AD-27: Web API binding allowlist.
- AD-30: fallback déclaratif sans JS implicite.
- NFR4: JavaScript seulement hors core.
- NFR9: `.wasm` réel pour l'interactivité MVP.

## Tasks / Subtasks

- [x] Ajouter `validate_build_artifact_policy`.
- [x] Exporter la policy depuis `wex_compiler`.
- [x] Brancher `wexc build` sur le gate d'artefact après copie Wasm et avant `report.json`.
- [x] Tester policy positive et missing Wasm.
- [x] Tester CLI build invalide sans rapport final.
- [x] Valider `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test e2e_product_card build_artifact_policy`
- `cargo test -p wexc --test cli build_command`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Policy logique et policy d'artefact restent composables.
- Le CLI ne produit pas de `report.json` final sur source invalide.
- Un composant interactif doit avoir un Wasm réellement écrit pour passer la policy d'artefact.

### File List

- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `crates/wex_compiler/tests/e2e_product_card.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/7-1-cli-ci-report-policy-gates.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

## Change Log

- 2026-08-05: Story créée, implémentée, revue et passée en `done`.

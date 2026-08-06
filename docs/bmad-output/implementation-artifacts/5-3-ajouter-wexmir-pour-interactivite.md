---
baseline_commit: NO_VCS
---

# Story 5.3: Ajouter WexMIR pour interactivité

Status: done

## Story

As a mainteneur Wex,
I want une IR dédiée aux events, effects, ownership et cleanup,
so that la génération Wasm ne porte pas directement toute la sémantique runtime.

## Acceptance Criteria

1. **Given** `ProductCard` contient un handler `onClick`  
   **When** `WexMIR` est planifié depuis `RenderIR`  
   **Then** il liste le handler avec event, payload, effect et `RenderIR NodeId`

2. **Given** un handler interactif existe  
   **When** `WexMIR` est produit  
   **Then** il déclare `ComponentInstance` comme ownership et `listener.detach` comme cleanup

3. **Given** un `WexMIR` valide  
   **When** `plan_wasm_from_wex_mir` est appelé  
   **Then** il produit le même `WasmPlan` stable que `plan_wasm`

4. **Given** `plan_wasm` est appelé avec un `RenderComponent`  
   **When** la planification s'exécute  
   **Then** elle passe par `WexMIR` avant le `WasmPlan`

## Requirements

- AD-35: WexMIR pour interactivité.
- AD-28: mutations DOM détenues par Rust/Wasm runtime.
- AD-12/AD-27: ownership et cleanup visibles.

## Tasks / Subtasks

- [x] Ajouter le module `wex_mir`. (AC: 1, 2)
  - [x] Définir `WexMirComponent`.
  - [x] Définir `WexMirHandler`.
  - [x] Définir `WexMirError`.
  - [x] Exposer `plan_wex_mir`.

- [x] Brancher WexMIR dans WasmPlan. (AC: 3, 4)
  - [x] Ajouter `plan_wasm_from_wex_mir`.
  - [x] Faire passer `plan_wasm` par `plan_wex_mir`.
  - [x] Préserver les entrypoints et le code Rust généré.
  - [x] Propager les erreurs WexMIR comme `WasmBuildError::MirInvalid`.

- [x] Tests et validations. (AC: 1, 2, 3, 4)
  - [x] Test handler WexMIR ProductCard.
  - [x] Test ownership/cleanup WexMIR.
  - [x] Test WasmPlan depuis WexMIR.
  - [x] Tests Wasm existants.
  - [x] Tests CLI build.
  - [x] `cargo fmt --check`.
  - [x] `cargo check`.
  - [x] `cargo test`.

## Dev Notes

### Scope

Cette story crée WexMIR comme couche minimale pour les handlers MVP. Elle ne modélise pas encore state complet, diff DOM ou allocation mémoire détaillée.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test wex_mir` rouge initial: API WexMIR absente.
- `cargo test -p wex_compiler --test wex_mir`
- `cargo test -p wex_compiler --test emit_wasm`
- `cargo test -p wexc --test cli`
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- `WexMIR` ajouté entre `RenderIR` et `WasmPlan`.
- Chaque handler WexMIR référence event, payload, effect, `RenderIR NodeId`, ownership et cleanup.
- `plan_wasm` utilise maintenant `plan_wex_mir` puis `plan_wasm_from_wex_mir`.
- Les erreurs WexMIR invalides sont propagées comme `WasmBuildError::MirInvalid`.

### File List

- `crates/wex_compiler/src/wex_mir/mod.rs`
- `crates/wex_compiler/src/emit_wasm/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/wex_mir.rs`
- `crates/wexc/src/main.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/5-3-ajouter-wexmir-pour-interactivite.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- WexMIR is now in the critical path for Wasm planning.
- The implementation keeps the MVP handler model narrow but makes ownership and cleanup explicit.
- This gives the next runtime work a better home than `emit_wasm`.

## Change Log

- 2026-08-05: Story 5.3 créée, implémentée, revue et passée en `done`.

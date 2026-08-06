---
baseline_commit: NO_VCS
---

# Story 10.1: DOM lifecycle bindings

Status: done

## Story

As a développeur Wex,
I want les besoins DOM et lifecycle soient déclarés dans les bindings générés,
so that l'ownership DOM et le cleanup soient visibles sans introduire de runtime JavaScript applicatif.

## Acceptance Criteria

1. **Given** ProductCard contient un handler interactif  
   **When** `plan_bindings` s'exécute  
   **Then** il inclut `dom.handle` et `component.unmount`.

2. **Given** `component.unmount` est émis  
   **When** le binding est inspecté  
   **Then** `cleanup_required` vaut `true`.

3. **Given** ProductCard est buildé par CLI  
   **When** `.bindings.json` est lu  
   **Then** les bindings DOM/lifecycle sont présents.

## Requirements

- AD-11: DOM comme frontière hôte.
- AD-12: mémoire runtime détenue par l'instance composant.
- AD-26/AD-27: bindings Web API générés et allowlistés.

## Tasks / Subtasks

- [x] Émettre `dom.handle`.
- [x] Émettre `component.unmount`.
- [x] Marquer `component.unmount` cleanup-required.
- [x] Ajouter tests unitaires bindings.
- [x] Ajouter assertions CLI.
- [x] Valider `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test bindings`
- `cargo test -p wexc --test cli`
- `cargo test`

### Completion Notes List

- Les bindings lifecycle sont ajoutés une seule fois par composant interactif.
- Ils référencent le root `RenderIR NodeId`.
- Aucun JS core ou bootstrap JS n'a été ajouté.

### File List

- `crates/wex_compiler/src/bindings/mod.rs`
- `crates/wex_compiler/tests/bindings.rs`
- `crates/wex_compiler/tests/report.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/10-1-dom-lifecycle-bindings.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

## Change Log

- 2026-08-05: Story créée, implémentée, revue et passée en `done`.

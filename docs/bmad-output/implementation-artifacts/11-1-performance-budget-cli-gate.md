---
baseline_commit: NO_VCS
---

# Story 11.1: Performance budget CLI gate

Status: done

## Story

As a développeur Wex,
I want `wexc build` puisse échouer sur budget de transfert initial,
so that la promesse “rapide et léger” soit un contrat mesurable.

## Acceptance Criteria

1. **Given** ProductCard est buildé avec un budget généreux  
   **When** `--max-initial-bytes 100000` est passé  
   **Then** le build réussit.

2. **Given** ProductCard est buildé avec un budget trop faible  
   **When** `--max-initial-bytes 1` est passé  
   **Then** le build échoue avant le `report.json` final.

3. **Given** la valeur budget est invalide  
   **When** `--max-initial-bytes big` est passé  
   **Then** la CLI échoue avec une erreur explicite.

## Requirements

- NFR2: mesurer/estimer poids initial.
- AD-21: CI policy gates.
- Epic 8: performance report avec bytes HTML/CSS/Wasm/JS.

## Tasks / Subtasks

- [x] Ajouter calcul total transfert initial.
- [x] Ajouter validateur budget.
- [x] Exporter API compiler.
- [x] Ajouter flag CLI `--max-initial-bytes`.
- [x] Ajouter tests CLI.
- [x] Valider `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wexc --test cli budget`
- `cargo test -p wexc --test cli`
- `cargo test`

### Completion Notes List

- Le budget additionne HTML, CSS, Wasm et JS depuis `ReportPlan`.
- La validation arrive après mesure réelle du Wasm.
- Une violation budget sort non-zero et évite le rapport final.

### File List

- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/11-1-performance-budget-cli-gate.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

## Change Log

- 2026-08-05: Story créée, implémentée, revue et passée en `done`.

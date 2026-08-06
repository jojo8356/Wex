---
baseline_commit: NO_VCS
---

# Story 8.1: Performance reporting and size gates

Status: done

## Story

As a développeur Wex,
I want le `report.json` mesure hydratation et tailles initiales,
so that la promesse “pages plus rapides et plus légères” soit vérifiable en CI.

## Acceptance Criteria

1. **Given** ProductCard est planifié  
   **When** `emit_report_json(...)` s'exécute  
   **Then** le rapport contient `performance.hydration` et `performance.initial_transfer`.

2. **Given** ProductCard est buildé par CLI  
   **When** `report.json` est lu  
   **Then** `html_bytes`, `css_bytes` et `wasm_bytes` sont non nuls, et `js_bytes` vaut 0.

3. **Given** un rapport interactif garde `wasm_bytes: 0`  
   **When** la policy d'artefact s'exécute  
   **Then** elle échoue avec un message sur les bytes Wasm.

## Requirements

- FR21: rapport sécurité, accessibilité, performance, compatibilité et dépendance JS.
- NFR2: mesurer ou estimer poids initial, CSS, Wasm, hydratation et JS.
- NFR4: chemin core `js_dependency: []`.
- AD-18: report artifact versionné.
- AD-21: CI policy gates.

## Tasks / Subtasks

- [x] Ajouter structures performance dans `ReportPlan`.
- [x] Calculer tailles HTML/CSS depuis les sorties émises.
- [x] Enregistrer taille Wasm réelle depuis l'artefact CLI.
- [x] Sérialiser `performance` dans `report.json`.
- [x] Bloquer JS bytes non nuls et Wasm bytes nuls pour interactif.
- [x] Ajouter tests report, policy et CLI.
- [x] Valider `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test report`
- `cargo test -p wex_compiler --test e2e_product_card`
- `cargo test -p wexc --test cli`
- `cargo test`

### Completion Notes List

- `report.json.performance` expose hydratation, `html_bytes`, `css_bytes`, `wasm_bytes`, `js_bytes`.
- ProductCard build réel mesuré: `html_bytes:258`, `css_bytes:154`, `wasm_bytes:438`, `js_bytes:0`.
- La policy refuse un build interactif avec `wasm_bytes:0`.

### File List

- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wexc/src/main.rs`
- `crates/wex_compiler/tests/report.rs`
- `crates/wex_compiler/tests/e2e_product_card.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/8-1-performance-reporting-and-size-gates.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

## Change Log

- 2026-08-05: Story créée, implémentée, revue et passée en `done`.

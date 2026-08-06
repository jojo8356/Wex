---
baseline_commit: NO_VCS
---

# Story 6.4: Browser baseline v1 dans report JSON

Status: done

## Story

As a développeur Wex ou agent CI,
I want le baseline navigateur dans `report.json`,
so that la compatibilité déclarée soit lisible et vérifiable.

## Acceptance Criteria

1. **Given** ProductCard compile  
   **When** `emit_report_json(...)` est appelé  
   **Then** le rapport contient `browser_baseline.v1`.

2. **Given** le baseline MVP est inspecté  
   **When** `BrowserBaseline::v1()` est appelé  
   **Then** il déclare `modern_evergreen`, `requires_wasm: true` et `requires_event_target: true`.

## Requirements

- AD-18: rapport versionné depuis `ReportPlan`.
- AD-29: table `browser_baseline.v1`.
- NFR4: frontière navigateur minimale et explicite.

## Tasks / Subtasks

- [x] Ajouter `BrowserBaseline::v1()`.
- [x] Ajouter `browser_baseline_v1_json()`.
- [x] Ajouter `BrowserBaselineReport` dans `ReportPlan`.
- [x] Sérialiser le bloc `baseline` dans `report.json`.
- [x] Tester le rapport et le baseline Rust.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test capabilities`
- `cargo test -p wex_compiler --test report`
- `cargo test`

### Completion Notes List

- Le rapport contient les versions dans `capability_tables` et les exigences concrètes dans `baseline`.
- Le baseline MVP reste `modern_evergreen` et assume Wasm + event target.

### File List

- `crates/wex_compiler/src/capabilities/mod.rs`
- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/tests/capabilities.rs`
- `crates/wex_compiler/tests/report.rs`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

## Change Log

- 2026-08-05: Story créée, implémentée et passée en `done`.

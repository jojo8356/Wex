---
baseline_commit: NO_VCS
---

# Story 6.1: HTML capabilities v1 JSON et Rust map

Status: done

## Story

As a développeur Wex,
I want une table HTML versionnée et testable,
so that le compilateur sache quelles sorties HTML directes sont supportées par le MVP.

## Acceptance Criteria

1. **Given** les capacités HTML MVP sont inspectées  
   **When** `html_capabilities_v1_json()` est appelé  
   **Then** le JSON expose `html_capabilities.v1` et les features HTML supportées.

2. **Given** le compilateur valide une feature HTML  
   **When** `is_html_capability_supported(...)` est appelé  
   **Then** les éléments MVP sont acceptés et les inconnus sont refusés.

## Requirements

- AD-29: tables de capacités navigateur versionnées.
- AD-33: tables en JSON inspectable et maps Rust statiques.

## Tasks / Subtasks

- [x] Ajouter `html_capabilities.v1` dans `capabilities`.
- [x] Ajouter le helper Rust `is_html_capability_supported`.
- [x] Tester que JSON et lookup couvrent les éléments MVP.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test capabilities`
- `cargo test`

### Completion Notes List

- HTML MVP supporté: `a`, `article`, `button`, `div`, `img`.
- Les features inconnues échouent via lookup Rust.

### File List

- `crates/wex_compiler/src/capabilities/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/capabilities.rs`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

## Change Log

- 2026-08-05: Story créée, implémentée et passée en `done`.

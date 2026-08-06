---
baseline_commit: NO_VCS
---

# Story 6.2: CSS capabilities v1 JSON et Rust map

Status: done

## Story

As a développeur Wex,
I want une table CSS versionnée et testable,
so that le MVP reste honnête sur les propriétés CSS directes qu'il sait vérifier.

## Acceptance Criteria

1. **Given** les capacités CSS MVP sont inspectées  
   **When** `css_capabilities_v1_json()` est appelé  
   **Then** le JSON expose `css_capabilities.v1` et les propriétés supportées.

2. **Given** le compilateur valide une feature CSS  
   **When** `is_css_capability_supported(...)` est appelé  
   **Then** les propriétés MVP sont acceptées et les inconnues sont refusées.

## Requirements

- AD-25: style scoped et inline style passent par validation dédiée.
- AD-29: tables de capacités navigateur versionnées.
- AD-33: tables en JSON inspectable et maps Rust statiques.

## Tasks / Subtasks

- [x] Ajouter `css_capabilities.v1` dans `capabilities`.
- [x] Ajouter le helper Rust `is_css_capability_supported`.
- [x] Tester que JSON et lookup couvrent les propriétés MVP.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test capabilities`
- `cargo test`

### Completion Notes List

- CSS MVP supporté: `display`, `gap`, `opacity`.
- Le scope reste volontairement étroit pour ne pas sur-vendre la compatibilité navigateur.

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

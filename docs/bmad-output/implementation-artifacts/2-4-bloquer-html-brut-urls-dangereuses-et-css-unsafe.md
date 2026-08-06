---
baseline_commit: NO_VCS
---

# Story 2.4: Bloquer HTML brut, URLs dangereuses et CSS unsafe

Status: done

## Story

As a développeur Wex,
I want que les sorties dangereuses soient refusées par défaut,
so that Wex ne génère pas de HTML/CSS exploitable.

## Acceptance Criteria

1. **Given** un composant insère du HTML brut sans type trusted/sanitized  
   **When** le security checker analyse le rendu  
   **Then** il bloque la compilation avec un diagnostic `unsafe_html`

2. **Given** un `href` ou `src` peut produire `javascript:`  
   **When** le security checker analyse l'URL  
   **Then** il bloque la compilation avec un diagnostic `url_checks`

3. **Given** un inline style interpole ou contient une valeur unsafe  
   **When** le CSS security checker analyse `InlineStyleBlock`  
   **Then** il bloque la compilation avec un diagnostic `unsafe_css`

4. **Given** une valeur CSS passe par un type ou validateur sûr  
   **When** le checker analyse la déclaration  
   **Then** elle peut être abaissée vers `RenderIR` plus tard

## Requirements

- FR10: bloquer HTML brut unsafe.
- FR11: bloquer URLs dangereuses.
- FR13: bloquer CSS inline unsafe.
- FR20: diagnostics structurés.
- NFR1: les checks sécurité sont bloquants.
- AD-6: sémantique HTML/CSS dédiée.
- AD-10: aucune sortie aval sans plan vérifié.
- AD-17/AD-25: style normalisé et validé avant émission.

## Tasks / Subtasks

- [x] Ajouter diagnostics sécurité. (AC: 1, 2, 3)
  - [x] Ajouter `WEX0401_UNSAFE_HTML`.
  - [x] Ajouter `WEX0402_DANGEROUS_URL`.
  - [x] Ajouter `WEX0403_UNSAFE_CSS`.

- [x] Bloquer HTML brut unsafe. (AC: 1, 4)
  - [x] Traiter `unsafeHtml(value: expr)` comme insertion HTML brute MVP.
  - [x] Accepter seulement si `expr` est de type `TrustedHtml`.
  - [x] Rejeter `RawHtml` ou type inconnu/non trusted.

- [x] Bloquer URLs dangereuses. (AC: 2)
  - [x] Vérifier attributs `href` et `src`.
  - [x] Rejeter string literal commençant par `javascript:` après trim/case-insensitive.
  - [x] Conserver les URLs typées/dynamiques pour checks plus complets ultérieurs.

- [x] Bloquer inline CSS unsafe. (AC: 3, 4)
  - [x] Vérifier `InlineStyleBlock`.
  - [x] Rejeter valeurs contenant `javascript:` ou `url(` dans le MVP.
  - [x] Accepter `token(...)`, valeurs simples et propriétés statiques.

- [x] Tests et validations. (AC: 1, 2, 3, 4)
  - [x] Test négatif HTML brut `RawHtml`.
  - [x] Test positif HTML brut `TrustedHtml`.
  - [x] Test négatif `href: "javascript:..."`.
  - [x] Test négatif inline CSS unsafe.
  - [x] Test positif inline CSS `token(...)`.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story reste dans `check`; elle ne produit pas encore `RenderIR`, HTML, CSS ou rapport.

### Previous Story Intelligence

- Story 2.3 vérifie déjà `disabled`, `onClick`, handlers et effets.
- `InlineStyleBlock` existe depuis Story 1.4.
- Les diagnostics `WEX04xx` marquent les violations sécurité bloquantes.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 2.3](_bmad-output/implementation-artifacts/2-3-verifier-attributs-html-handlers-et-effets.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps output generation out of scope.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test check` rouge initial: diagnostics sécurité absents.
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test -p wex_compiler --test check`
- `cargo test`

### Completion Notes List

- Diagnostics sécurité ajoutés: `WEX0401_UNSAFE_HTML`, `WEX0402_DANGEROUS_URL`, `WEX0403_UNSAFE_CSS`.
- `unsafeHtml(value: expr)` exige `TrustedHtml`; `RawHtml` est rejeté.
- `href`/`src` rejettent les string literals `javascript:` case-insensitive.
- Inline style rejette valeurs contenant `url(` ou `javascript:`.
- Inline style avec `token(...)` reste accepté.

### File List

- `crates/wex_compiler/src/check/mod.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/tests/check.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/2-4-bloquer-html-brut-urls-dangereuses-et-css-unsafe.md`

## Change Log

- 2026-08-05: Story 2.4 créée et mise en `ready-for-dev`.
- 2026-08-05: Checks sécurité HTML/URL/CSS implémentés; story mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- Aucun finding ouvert.

### Review Summary

- Revue locale: HTML brut trusted, URL `javascript:`, inline CSS unsafe, régressions ProductCard.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.

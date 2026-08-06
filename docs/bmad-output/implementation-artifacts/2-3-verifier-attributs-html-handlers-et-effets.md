---
baseline_commit: NO_VCS
---

# Story 2.3: Vérifier attributs HTML, handlers et effets

Status: done

## Story

As a développeur Wex,
I want que les attributs HTML et handlers soient typés,
so that les actions ne s'exécutent pas pendant le render et que les effets restent déclarés.

## Acceptance Criteria

1. **Given** `disabled: product.stock == 0`  
   **When** le checker analyse l'attribut  
   **Then** l'attribut est accepté comme `Bool`

2. **Given** `disabled: "false"`  
   **When** le checker analyse l'attribut  
   **Then** il rejette la valeur avec un diagnostic indiquant type attendu `Bool`, type reçu `String`

3. **Given** `onClick: event => cart.add(product.id)`  
   **When** le checker analyse le handler  
   **Then** il crée un handler typé avec payload event, effet `storage` et appel compatible

4. **Given** `onClick: cart.add(product.id)`  
   **When** le checker analyse le handler  
   **Then** il rejette l'expression parce qu'elle exécute une action pendant le render

5. **Given** un `client component` utilise un effet `secret` ou `database`  
   **When** le checker analyse l'effet  
   **Then** il bloque la compilation avec un diagnostic de frontière runtime

## Requirements

- FR7: vérifier les attributs HTML typés.
- FR8: vérifier les event handlers et rejeter les actions render-time.
- FR9: vérifier les effets autorisés côté `client component`.
- FR20: diagnostics structurés.
- AD-6: s'appuyer sur règles HTML dédiées, pas sur strings opaques.
- AD-15: handlers comme records typés, pas strings exécutables.
- AD-24: expressions typed/checked avant lowering.

## Tasks / Subtasks

- [x] Étendre le checker d'attributs. (AC: 1, 2)
  - [x] Identifier `disabled` comme attribut booléen MVP.
  - [x] Accepter `disabled` seulement si l'expression checkée est `Bool`.
  - [x] Ajouter diagnostic `WEX0306_ATTRIBUTE_TYPE_MISMATCH`.

- [x] Ajouter `HandlerBinding` MVP. (AC: 3, 4)
  - [x] Ajouter `HandlerBinding` dans `check`.
  - [x] Ajouter `handlers: Vec<HandlerBinding>` dans `CheckedComponent`.
  - [x] Accepter `onClick` uniquement si la valeur est une `HandlerLambda`.
  - [x] Rejeter `onClick: cart.add(product.id)` comme render-time action.
  - [x] Ajouter diagnostic `WEX0307_HANDLER_MUST_BE_LAMBDA`.

- [x] Vérifier effets MVP. (AC: 3, 5)
  - [x] Traiter `cart.add(...)` comme effet autorisé `storage`.
  - [x] Rejeter les appels vers effets non autorisés `secret` ou `database` dans `client component`.
  - [x] Ajouter diagnostic `WEX0308_RUNTIME_EFFECT_NOT_ALLOWED`.

- [x] Ajouter tests et validations. (AC: 1, 2, 3, 4, 5)
  - [x] Test positif `disabled: product.stock == 0`.
  - [x] Test négatif `disabled: "false"`.
  - [x] Test positif `onClick: event => cart.add(product.id)` avec handler `storage`.
  - [x] Test négatif `onClick: cart.add(product.id)`.
  - [x] Test négatif effet `secret` ou `database`.
  - [x] Vérifier `cargo fmt --check`, `cargo check`, `cargo test`.

## Dev Notes

### Scope

Cette story ajoute les premiers attributs HTML typés et handlers. Elle ne doit pas faire sécurité URL/CSS, accessibilité, RenderIR ou Wasm emission.

### Previous Story Intelligence

- Story 2.1/2.2 ont déjà `CheckedExpr`, scope, field access, `Option<T>` et conditions `Bool`.
- `CartActions.add` existe comme stub domaine; Story 2.3 doit le transformer en handler explicitement typé.

## References

- [Epics and Stories](_bmad-output/planning-artifacts/epics.md)
- [Architecture Spine](_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md)
- [Story 2.2](_bmad-output/implementation-artifacts/2-2-verifier-option-t-et-conditions-typees.md)

## Validation Checklist Result

- Story has explicit status `ready-for-dev`.
- Story keeps security/a11y/output work out of scope.
- No unanswered blocker remains for implementation.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test check` rouge initial: diagnostics handler/attributs et `handlers` absents.
- `cargo fmt`
- `cargo fmt --check`
- `cargo check`
- `cargo test -p wex_compiler --test check`
- `cargo test`

### Completion Notes List

- Ajout de `HandlerBinding` et `CheckedComponent.handlers`.
- Ajout du typage MVP de `disabled` comme `Bool`.
- Rejet de `disabled: "false"` via `WEX0306_ATTRIBUTE_TYPE_MISMATCH`.
- Rejet de `onClick` non-lambda via `WEX0307_HANDLER_MUST_BE_LAMBDA`.
- `onClick: event => cart.add(product.id)` produit un handler avec payload `Event` et effet `storage`.
- Rejet des effets `secret`/`database` via `WEX0308_RUNTIME_EFFECT_NOT_ALLOWED`.

### File List

- `crates/wex_compiler/src/check/mod.rs`
- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/tests/check.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/2-3-verifier-attributs-html-handlers-et-effets.md`

## Change Log

- 2026-08-05: Story 2.3 créée et mise en `ready-for-dev`.
- 2026-08-05: Checks attributs/handlers/effets implémentés; story mise en `done`.

## Senior Developer Review (AI)

Outcome: Approve

Review date: 2026-08-05

### Findings

- Aucun finding ouvert.

### Review Summary

- Revue locale: attributs booléens, lambda obligatoire, effet `storage`, rejet effets interdits.
- Validations finales: `cargo fmt --check`, `cargo check`, `cargo test`.

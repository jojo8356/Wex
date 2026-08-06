---
title: 'Story 13.1: NameGraph TypedIR inspect verify'
status: done
created: 2026-08-05
updated: 2026-08-05
parent: spec-epic-13-to-16-compiler-passes-inspect-verify.md
---

# Story 13.1: NameGraph TypedIR inspect verify

## Résumé

Wex expose maintenant les premières passes issues du benchmark des grands langages: NameGraph/Binder, TypedIR, WexMIR CFG-like, inspection CLI et vérification d'artefacts.

## Implémentation

- `NameGraph` liste types, composants, params, handlers, classes scoped et local bindings.
- `TypedIR` formalise les expressions typées et handlers vérifiés.
- `WexMIR` contient des `WexMirBasicBlock`, `WexMirStatement` et `WexMirTerminator`.
- `wexc inspect --emit` couvre tokens, ast, hir, name-graph, typed-ir, render-ir, wex-mir, patch-plan, html-plan, css-plan, wasm-plan, bindings et report.
- `wexc verify` valide les invariants core du rapport.
- `wexc verify --strict` valide aussi la présence des artefacts de distribution ProductCard.

## Tests

- `cargo fmt`
- `cargo test`

Tous passés le 2026-08-05.


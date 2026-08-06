---
title: 'Epic 13-16: Compiler passes, inspect and verify'
status: done
created: 2026-08-05
updated: 2026-08-05
source_research:
  - _bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md
---

# Epic 13-16: Compiler passes, inspect and verify

## Intent

Transformer les recommandations du benchmark des grands compilateurs en fondations concrètes: `NameGraph/Binder`, `TypedIR`, WexMIR CFG-like, inspection par phase et vérification d'artefacts.

## Scope Implémenté

- Ajout `name_graph` comme binder inspectable depuis `HIR`.
- Ajout `typed_ir` comme artefact explicite depuis `CheckedProgram`.
- Extension `WexMIR` avec basic blocks, statements et terminator.
- Ajout `wexc inspect --emit <phase>`.
- Ajout `wexc verify <report.json>` et `wexc verify --strict <dist-dir>`.

## Acceptance Criteria

**Given** `ProductCard.wex`  
**When** `wexc inspect --emit name-graph ProductCard.wex` est lancé  
**Then** la sortie JSON liste types, composants, params, handlers, classes scoped et bindings locaux.

**Given** `ProductCard.wex`  
**When** `wexc inspect --emit typed-ir ProductCard.wex` est lancé  
**Then** la sortie JSON liste le composant, les expressions typées et le handler `onClick` avec effet `storage`.

**Given** `ProductCard.wex`  
**When** WexMIR est planifié  
**Then** il contient un block CFG-like par handler avec read event, dispatch effect, queue patch batch et return-to-host.

**Given** un build ProductCard réussi  
**When** `wexc verify report.json` est lancé  
**Then** le rapport est accepté seulement si les invariants core Wex sont présents.

**Given** un build ProductCard réussi  
**When** `wexc verify --strict dist/` est lancé  
**Then** les artefacts HTML, CSS, deferred CSS, Wasm, bindings, patch, wexload et report sont tous requis.

## Code Map

- `crates/wex_compiler/src/name_graph/mod.rs` -- NameGraph/Binder depuis HIR.
- `crates/wex_compiler/src/typed_ir/mod.rs` -- TypedIR depuis CheckedProgram.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- WexMIR CFG-like minimal.
- `crates/wexc/src/main.rs` -- commandes `inspect` et `verify`.
- `crates/wex_compiler/tests/name_graph.rs` -- tests NameGraph.
- `crates/wex_compiler/tests/typed_ir.rs` -- tests TypedIR.
- `crates/wex_compiler/tests/wex_mir.rs` -- tests CFG-like.
- `crates/wexc/tests/cli.rs` -- tests inspect/verify.

## Verification

- `cargo fmt` -- passed.
- `cargo test` -- passed.

## Design Notes

- `NameGraph` est encore dérivé du HIR; il ne remplace pas encore la logique interne du checker.
- `TypedIR` formalise la sortie du checker sans migrer tout le lowerer dans ce lot.
- `WexMIR` adopte une forme CFG-like minimale pour poser la norme `BasicBlock -> Statement -> Terminator`.
- `verify` est volontairement string-based dans ce lot pour rester dependency-free. Un parser JSON strict pourra remplacer cette couche quand le schema sera stabilisé.

## Remaining Work

- Migrer le checker pour consommer `NameGraph`.
- Migrer le lowerer pour consommer `TypedIR`.
- Ajouter serializers JSON complets pour tous les IRs, pas seulement `NameGraph` et `TypedIR`.
- Ajouter extraction dynamique des noms d'artefacts dans `verify --strict` au lieu de supposer `ProductCard`.
- Ajouter `wexc inspect --component <Name>`.


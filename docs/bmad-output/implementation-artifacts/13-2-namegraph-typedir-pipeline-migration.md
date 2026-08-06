---
title: '13-2 NameGraph and TypedIR pipeline migration'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
source_research:
  - _bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md
---

# 13-2: NameGraph and TypedIR Pipeline Migration

## Intent

Transformer les décisions du benchmark compiler en pipeline réellement exécuté: `NameGraph` doit gouverner le checker, et `TypedIR` doit pouvoir gouverner le lowering vers `RenderIR`.

## Scope Implémenté

- `NameGraph` porte maintenant les champs de types, les types de params, les types de handlers, les classes scoped et les spans utiles.
- `check_hir_program` construit un `NameGraph` et délègue à `check_hir_program_with_name_graph`.
- `TypeTable` est construite depuis `NameGraph`, plus directement depuis le HIR.
- Le scope des params composant est alimenté depuis `ComponentNameEntry`.
- Ajout `lower_hir_to_render_ir_with_typed_ir`.
- Ajout `lower_program_to_render_ir_with_typed_ir`.
- Le CLI `build` et `inspect --emit render-ir|plans` passent par `TypedIR` avant `RenderIR`.
- Ajout `emit_wex_mir_json`.
- `wexc inspect --emit wex-mir` émet maintenant du JSON stable au lieu d'un dump Debug Rust.

## Acceptance Criteria

**Given** un `NameGraph` dont le type de param composant est modifié  
**When** `check_hir_program_with_name_graph` est lancé  
**Then** le checker utilise ce type et rejette `MissingType`.

**Given** un `NameGraph` dont le type d'un champ déclaré est modifié  
**When** le checker type `product.name`  
**Then** le `CheckedExpr` reflète le type issu du graphe.

**Given** un `TypedProgram` issu du checker  
**When** `lower_program_to_render_ir_with_typed_ir` est lancé  
**Then** il produit le même `RenderIR` que l'ancien chemin `CheckedProgram`.

**Given** `wexc build` ou `wexc inspect`  
**When** le lowering est nécessaire  
**Then** le CLI passe par `TypedIR` avant `RenderIR`.

**Given** `ProductCard.wex`  
**When** `wexc inspect --emit wex-mir` est lancé  
**Then** la sortie contient `component_name`, `handlers`, `blocks`, `statements` et `terminator` en JSON machine-readable.

## Code Map

- `crates/wex_compiler/src/name_graph/mod.rs` -- metadata de noms, types, champs, params, handlers et classes.
- `crates/wex_compiler/src/check/mod.rs` -- checker branché sur `NameGraph`.
- `crates/wex_compiler/src/lower/mod.rs` -- API de lowering depuis `TypedIR`.
- `crates/wex_compiler/src/wex_mir/mod.rs` -- serializer JSON stable pour WexMIR.
- `crates/wexc/src/main.rs` -- CLI build/inspect sur pipeline `TypedIR`.
- `crates/wex_compiler/tests/check.rs` -- preuves que le checker consomme `NameGraph`.
- `crates/wex_compiler/tests/lower.rs` -- preuve d'équivalence `TypedIR -> RenderIR`.
- `crates/wex_compiler/tests/name_graph.rs` -- JSON enrichi et inspectable.
- `crates/wex_compiler/tests/wex_mir.rs` -- JSON WexMIR machine-readable.
- `crates/wexc/tests/cli.rs` -- attente JSON `NameGraph` enrichie.

## Verification

- `cargo test -p wex_compiler --test lower --test typed_ir --test check --test name_graph` -- passed.
- `cargo test -p wexc --test cli` -- passed.
- `cargo test -p wex_compiler --test wex_mir` -- passed.

## Design Notes

La migration reste compatible avec les APIs existantes. `CheckedProgram` existe encore pour éviter un gros refactor simultané, mais le chemin CLI passe déjà par `TypedIR`, ce qui rend le pipeline canonique plus vrai sans casser les modules aval.

## Remaining Work

- Remplacer progressivement les conversions `TypedIR -> CheckedComponent` internes par des structures RenderIR qui référencent directement `TypedExpression`.
- Ajouter JSON stable pour `RenderIR`, `WexMIR`, `HtmlPlan`, `CssPlan` et `WasmPlan`.
- Faire vérifier par `wexc verify` la cohérence entre report, bindings, patch plan, manifest Wasm et fichier `.wasm`.

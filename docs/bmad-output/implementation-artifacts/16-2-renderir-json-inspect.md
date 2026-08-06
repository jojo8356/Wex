---
title: '16-2 RenderIR JSON inspect'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
source_research:
  - _bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md
---

# 16-2: RenderIR JSON Inspect

## Intent

Rendre `RenderIR` inspectable comme contrat machine-readable stable. Le benchmark des grands compilers recommande des dumps de passes structurés; Wex doit donc éviter les dumps Debug Rust pour les phases centrales.

## Scope Implémenté

- Ajout `emit_render_ir_json`.
- Export public depuis `wex_compiler`.
- `wexc inspect --emit render-ir` émet maintenant du JSON.
- Le JSON inclut:
  - composants;
  - props;
  - handlers;
  - evidence composant;
  - tree de nodes;
  - `node_id`;
  - kind/tag;
  - staticness;
  - attrs;
  - classes;
  - conditions typées;
  - preuves accessibilité;
  - preuves sécurité.

## Acceptance Criteria

**Given** `ProductCard.wex`  
**When** `wexc inspect --emit render-ir ProductCard.wex` est lancé  
**Then** la sortie contient `components`, `kind`, `staticness`, `security` et `accessibility` en JSON.

**Given** la sortie `render-ir`  
**When** elle est inspectée par test CLI  
**Then** elle ne contient plus `RenderProgram`, signe de dump Debug Rust.

## Code Map

- `crates/wex_compiler/src/ir/mod.rs` -- serializer JSON RenderIR.
- `crates/wex_compiler/src/lib.rs` -- export `emit_render_ir_json`.
- `crates/wexc/src/main.rs` -- `inspect --emit render-ir` branché sur JSON.
- `crates/wex_compiler/tests/lower.rs` -- test serializer RenderIR.
- `crates/wexc/tests/cli.rs` -- test CLI inspect RenderIR.

## Verification

- `cargo test -p wex_compiler --test lower` -- passed.
- `cargo test -p wexc --test cli` -- passed.

## Remaining Work

- Ajouter JSON stable pour `HtmlPlan`.
- Ajouter JSON stable pour `CssPlan`.
- Ajouter JSON stable pour `WasmPlan`.

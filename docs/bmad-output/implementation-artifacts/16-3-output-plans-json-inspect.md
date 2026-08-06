---
title: '16-3 Output plans JSON inspect'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
source_research:
  - _bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md
---

# 16-3: Output Plans JSON Inspect

## Intent

Stabiliser les sorties `inspect` des plans aval. Après `RenderIR` et `WexMIR`, les plans HTML, CSS et Wasm doivent eux aussi être machine-readable, parce qu'ils sont les contrats directs avant émission `.html`, `.css` et `.wasm`.

## Scope Implémenté

- Ajout `emit_html_plan_json`.
- Ajout `emit_css_plan_json`.
- Ajout `emit_wasm_plan_json`.
- Exports publics depuis `wex_compiler`.
- `wexc inspect --emit html-plan` sort maintenant du JSON.
- `wexc inspect --emit css-plan` sort maintenant du JSON.
- `wexc inspect --emit wasm-plan` sort maintenant du JSON.
- Le JSON WasmPlan expose les handlers, entrypoints, tailles `cargo_toml_bytes` et `lib_rs_bytes`, mais ne dump pas le Rust généré complet.

## Acceptance Criteria

**Given** `ProductCard.wex`  
**When** `wexc inspect --emit html-plan` est lancé  
**Then** la sortie contient `component_name`, `root`, `hydration`, `attrs` et `children` en JSON.

**Given** `ProductCard.wex`  
**When** `wexc inspect --emit css-plan` est lancé  
**Then** la sortie contient `rules`, `inline_styles`, selectors et declarations en JSON.

**Given** `ProductCard.wex`  
**When** `wexc inspect --emit wasm-plan` est lancé  
**Then** la sortie contient crate, handlers, entrypoints et effets en JSON, sans dump de source Rust complet.

## Code Map

- `crates/wex_compiler/src/emit_html/mod.rs` -- serializer JSON HtmlPlan.
- `crates/wex_compiler/src/emit_css/mod.rs` -- serializer JSON CssPlan.
- `crates/wex_compiler/src/emit_wasm/mod.rs` -- serializer JSON WasmPlan.
- `crates/wex_compiler/src/lib.rs` -- exports publics.
- `crates/wexc/src/main.rs` -- branchement `inspect`.
- `crates/wex_compiler/tests/emit_html.rs` -- test JSON HtmlPlan.
- `crates/wex_compiler/tests/emit_css.rs` -- test JSON CssPlan.
- `crates/wex_compiler/tests/emit_wasm.rs` -- test JSON WasmPlan.
- `crates/wexc/tests/cli.rs` -- test CLI des trois sorties.

## Verification

- `cargo test -p wex_compiler --test emit_html --test emit_css --test emit_wasm` -- passed.
- `cargo test -p wexc --test cli` -- passed.

## Remaining Work

- JSON stable pour `tokens`, `ast` et `hir` si on veut supprimer tous les dumps Debug.
- Parser JSON partagé pour `verify` quand les schemas seront figés.

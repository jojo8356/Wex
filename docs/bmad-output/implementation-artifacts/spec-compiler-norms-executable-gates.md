---
title: 'Compiler norms executable gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '{project-root}/_bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md'
  - '{project-root}/_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Les décisions du benchmark des grands langages doivent devenir des garanties exécutables, pas seulement de la documentation. Le point faible actuel est `verify --strict`, encore couplé à `ProductCard`, et quelques sorties d'inspection encore trop debug pour devenir des contrats tooling.

**Approach:** Rendre `wexc verify --strict` piloté par `report.json.outputs`, renforcer les tests sur composants non-ProductCard, et stabiliser les sorties inspect déjà planifiées en gardant le core sans dépendance JS ni dépendance runtime inutile.

## Boundaries & Constraints

**Always:** Garder le core Rust/Wasm-first; ne pas ajouter de dépendance JavaScript; garder les emitters découplés de l'AST brut; vérifier les artefacts depuis les plans/report; préserver les commandes existantes.

**Ask First:** Ajouter une dépendance JSON externe; changer le schema public de `report.json`; retirer une sortie existante.

**Never:** Revenir à des noms d'artefacts hard-codés; accepter `optional_javascript` dans un report core; déplacer des checks de sécurité en warning.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Strict verify generic | Build `MultiComponent.wex --component MiniCard`, then run `wexc verify --strict dist/` | Verify reads `MiniCard.*` output names from `report.json` and passes | Missing listed artifact fails with its concrete path |
| Report verify | Run `wexc verify report.json` | Core zero-JS and Wasm/loading/patch markers are checked | Missing invariant marker fails |
| Inspect stable plan | Run `wexc inspect --emit patch-plan ProductCard.wex` | Machine-readable JSON remains emitted | Invalid source fails before output |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- CLI commands `inspect`, `verify`, build pipeline, strict artifact checking.
- `crates/wexc/tests/cli.rs` -- CLI coverage for build, inspect, verify and generic component selection.
- `crates/wex_compiler/src/report/mod.rs` -- report schema and emitted output names.
- `crates/wex_compiler/src/patch_plan/mod.rs` -- JSON output already used by inspect/verify evidence.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- derive strict artifact list from `report.json.outputs` -- remove ProductCard coupling.
- [x] `crates/wexc/src/main.rs` -- add `wexc inspect --component <Name>` for plan-level inspection -- align inspect with build component selection.
- [x] `crates/wexc/tests/cli.rs` -- add generic strict verify coverage using a selected non-ProductCard component -- prove report-driven outputs.
- [x] `crates/wexc/tests/cli.rs` -- add inspect component-selection coverage -- prove multi-component tooling.
- [x] `_bmad-output/implementation-artifacts/spec-compiler-norms-executable-gates.md` -- mark completed work and verification -- keep BMAD trace current.

**Acceptance Criteria:**
- Given a report for `MiniCard`, when `wexc verify --strict <dist>` runs, then it requires `MiniCard.html`, `MiniCard.css`, `MiniCard.deferred.css`, `MiniCard.wasm`, `MiniCard.bindings.json`, `MiniCard.patch.json`, and `MiniCard.wexload.json`.
- Given a multi-component source, when `wexc inspect --emit patch-plan --component MiniCard` runs, then the emitted plan is for `MiniCard`.
- Given a report missing a required core invariant marker, when `wexc verify` runs, then it fails.
- Given the test suite runs, when `cargo fmt --check && cargo test` completes, then all tests pass.

## Spec Change Log

## Design Notes

`verify --strict` intentionally uses a narrow schema-aware extractor instead of a broad ad hoc parser. The project currently avoids dependencies in `wexc`; adding full JSON parsing should wait until the report schema is stabilized and shared parsing is introduced.

## Verification

**Commands:**
- `cargo fmt --check` -- expected: no formatting diffs.
- `cargo test` -- expected: all tests pass.

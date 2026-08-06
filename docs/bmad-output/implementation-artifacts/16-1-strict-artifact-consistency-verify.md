---
title: '16-1 Strict artifact consistency verify'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
source_research:
  - _bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md
---

# 16-1: Strict Artifact Consistency Verify

## Intent

Faire évoluer `wexc verify --strict` d'un simple contrôle d'existence vers un contrôle de cohérence du bundle Wex: `report.json`, bindings, patch plan, manifest Wasm et `.wasm` doivent raconter la même chose.

## Scope Implémenté

- `verify --strict` lit toujours les noms d'artefacts depuis `report.json.outputs`.
- Ajout de contrôles croisés entre `report.json` et les artefacts générés.
- Vérification du nom de composant dans `.bindings.json`, `.patch.json` et `.wexload.json`.
- Vérification que `.wexload.json` pointe vers le même `.wasm` que `report.json`.
- Vérification de markers runtime critiques:
  - `click.event`
  - `listener.attach`
  - `listener.detach`
  - `dom.handle`
  - `component.unmount`
  - `dom.apply_patch_batch`
  - `approved_by_architecture:true`
  - `cleanup_required:true`
  - `single_host_call_per_interaction`
  - `instantiateStreaming`
  - `application/wasm`
  - `blocks_first_render:false`
- Vérification non-empty pour HTML et Wasm.

## Acceptance Criteria

**Given** un build valide de `ProductCard`  
**When** `wexc verify --strict <dist>` est lancé  
**Then** la vérification passe.

**Given** un build valide de `MiniCard` sélectionné depuis `MultiComponent.wex`  
**When** `wexc verify --strict <dist>` est lancé  
**Then** la vérification lit les noms `MiniCard.*` depuis le report et passe.

**Given** un `.wexload.json` dont le champ `wasm` ne correspond plus à `report.json.outputs.wasm`  
**When** `wexc verify --strict <dist>` est lancé  
**Then** la vérification échoue avec l'ancien et le nouveau nom Wasm visibles.

## Code Map

- `crates/wexc/src/main.rs` -- strict artifact consistency checks.
- `crates/wexc/tests/cli.rs` -- tests CLI strict verify success and corrupted manifest failure.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- tracking BMAD.

## Verification

- `cargo test -p wexc --test cli` -- passed.

## Design Notes

Le projet évite encore les dépendances externes dans `wexc`; les checks restent donc string/schema-aware. Ils ciblent les invariants du schema Wex actuel et devront être remplacés plus tard par un parser JSON partagé quand les schemas d'artefacts seront stabilisés.

CSS et deferred CSS peuvent être vides pour certains composants valides. Le strict verify vérifie donc leur présence via la boucle des outputs, mais ne force pas leur taille non nulle.

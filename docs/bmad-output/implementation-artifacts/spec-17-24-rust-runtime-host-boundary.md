---
title: '17-24 Rust Runtime Host Boundary'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-23-rust-runtime-engine-lazy-dispatch.md'
  - '_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** `wex_runtime_wasm` sait maintenant valider et exécuter un cycle runtime pur, mais aucune frontière Rust ne représente encore les Web APIs nécessaires au navigateur. Sans cette frontière, le branchement réel `EventTarget`/DOM risque de repousser la logique dans du JavaScript hôte non contrôlé.

**Approach:** ajouter une interface `RuntimeHost` en Rust qui matérialise les opérations host minimales: attach listener, assurer Wasm ready, dispatcher handler, appliquer patch batch et cleanup. Le moteur doit pouvoir s'exécuter contre un host fake en tests pour prouver l'ordre et le contrat zéro JS core avant l'adaptateur navigateur réel.

## Boundaries & Constraints

**Always:** le core runtime reste Rust-first; le plan `core_js_required: true` reste rejeté; l'ordre `ensure_wasm_ready -> dispatch_handler -> apply_patch_batch` est obligatoire; les bindings host restent nommés et vérifiables.

**Ask First:** toute extension qui ajoute une nouvelle Web API hors allowlist MVP, une nouvelle stratégie de loading, ou une dépendance JS obligatoire.

**Never:** ne pas implémenter un framework DOM, ne pas ajouter `wasm-bindgen` dans cette story, ne pas déplacer la validation du runtime vers JavaScript, ne pas accepter de handler sous forme de string exécutable.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Host mount | ProductCard plan avec listener `8/click` | `RuntimeHost::attach_listener(8, "click")` est appelé et l'état indique 1 listener | La validation existante rejette les plans invalides avant appel host |
| Host dispatch | Event `8/click` | ordre host: `ensure_wasm_ready(ProductCard_onClick_n1)`, `dispatch_handler(ProductCard_onClick_n1)`, `apply_patch_batch(dom.apply_patch_batch)` | Aucun appel host dispatch si listener ou dispatch binding manque |
| Host unmount | Plan avec `component.unmount` et `listener.detach` | le host reçoit les opérations cleanup prévues et l'état détache les listeners | Cleanup inconnu reste compté par le moteur pur mais ne force pas une Web API inventée |

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- moteur runtime Rust, validation plan, future frontière host.
- `crates/wex_runtime_wasm/tests/runtime_engine.rs` -- tests lifecycle purs existants.
- `crates/wex_runtime_wasm/tests/runtime_host.rs` -- nouveaux tests de frontière host fake.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- suivi story BMAD.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_runtime_wasm/src/lib.rs` -- ajouter `RuntimeHost` et méthodes `mount_with_host`, `dispatch_with_host`, `unmount_with_host` -- rendre la frontière Web API explicite et testable.
- [x] `crates/wex_runtime_wasm/src/lib.rs` -- factoriser la résolution listener/dispatch -- garantir la même sémantique entre moteur pur et moteur host.
- [x] `crates/wex_runtime_wasm/tests/runtime_host.rs` -- couvrir ordre host mount/dispatch/unmount et erreurs sans appels host parasites.
- [x] `_bmad-output/benchmark-runs/rust-runtime-host-boundary-2026-08-06` -- archiver sortie de test et résumé JSON.
- [x] `_bmad-output/implementation-artifacts/17-24-rust-runtime-host-boundary.md` -- écrire le résumé d'implémentation.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- marquer `17-24-rust-runtime-host-boundary: done`.

**Acceptance Criteria:**
- Given un plan ProductCard valide, when `mount_with_host` est appelé, then le host attache le listener DOM attendu sans rendre Wasm ready.
- Given un click `8/click`, when `dispatch_with_host` est appelé, then le host assure Wasm ready avant dispatch handler et applique le patch batch ensuite.
- Given un dispatch sans binding complet, when `dispatch_with_host` échoue, then aucun appel host dispatch n'est exécuté.
- Given `unmount_with_host`, when cleanup s'exécute, then le host détache les listeners et exécute `component.unmount` selon le plan.
- Given le runtime crate, when `cargo test -p wex_runtime_wasm` passe, then la frontière host est prouvée sans dépendance JS core.

## Verification

**Commands:**
- `cargo test -p wex_runtime_wasm` -- expected: tests runtime purs et host fake passent.
- `cargo fmt && cargo test` -- expected: workspace complet vert.

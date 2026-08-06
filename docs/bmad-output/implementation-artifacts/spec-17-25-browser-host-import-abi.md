---
title: '17-25 Browser Host Import ABI'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-24-rust-runtime-host-boundary.md'
  - '_bmad-output/planning-artifacts/research/technical-wasm-dom-host-abi-research-2026-08-06.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** le navigateur ne fournit pas encore un accès DOM direct et portable depuis Wasm seul. Sans ABI Wex explicite, l'adaptateur navigateur risquerait de devenir une couche JS opaque.

**Approach:** déclarer dans `wex_runtime_wasm` une ABI host minimale, stable et numérique pour les opérations navigateur nécessaires au runtime ProductCard. Cette ABI devient le contrat entre le core Rust/Wasm et les plateformes.

## Boundaries & Constraints

**Always:** l'ABI host doit être minimale, déclarée, testée, sans module ou nom d'import `js`, et basée sur des identifiants numériques `u32` plutôt que des chaînes dynamiques à travers la frontière Wasm.

**Ask First:** ajout d'une opération host nouvelle, ajout de résultats non vides, ou adoption de `wasm-bindgen` comme contrat core.

**Never:** ne pas prétendre que le DOM est directement accessible depuis Wasm portable aujourd'hui; ne pas ajouter de glue JS runtime non déclarée; ne pas déplacer la politique runtime hors Rust.

</frozen-after-approval>

## Code Map

- `crates/wex_runtime_wasm/src/lib.rs` -- déclaration `RuntimeHostOperation`, `RuntimeHostImport`, `RUNTIME_HOST_IMPORTS`.
- `crates/wex_runtime_wasm/tests/runtime_host_abi.rs` -- tests de couverture ABI.
- `_bmad-output/planning-artifacts/research/technical-wasm-dom-host-abi-research-2026-08-06.md` -- recherche et décision.

## Tasks & Acceptance

**Execution:**
- [x] Add typed host operation enum.
- [x] Add static host import table.
- [x] Use one explicit non-JS host module.
- [x] Keep ABI params numeric.
- [x] Test operation coverage, module naming and params.
- [x] Archive proof.

**Acceptance Criteria:**
- Given the runtime host ABI, when inspected by tests, then it declares exactly the six MVP operations.
- Given import metadata, when checked, then module/name do not depend on `js`.
- Given import params, when checked, then every boundary param is numeric `u32`.
- Given runtime tests, when run, then existing pure engine and host boundary tests still pass.

## Verification

**Commands:**
- `cargo test -p wex_runtime_wasm`


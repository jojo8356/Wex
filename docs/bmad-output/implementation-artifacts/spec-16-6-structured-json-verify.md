---
title: '16-6 Structured JSON Verify'
type: 'refactor'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md'
  - '_bmad-output/implementation-artifacts/spec-epic-13-to-16-compiler-passes-inspect-verify.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** `wexc verify` still proves several report and artifact contracts by scanning JSON text. That is too fragile for a compiler gate because whitespace, ordering, nested fields, or escaped strings can produce false failures or false positives.

**Approach:** Keep the current public report/artifact schemas, but parse report, bindings, patch plan, and Wasm loading manifest as JSON values before validating required fields. Preserve the existing zero-JS core policy, output path safety, and strict artifact consistency behavior.

## Boundaries & Constraints

**Always:** `verify --strict` must reject invalid JSON, missing required fields, wrong scalar values, missing binding names, missing cleanup proof, missing patch ops, and inconsistent Wasm loading manifest references. Error messages must identify the artifact or field that failed. Output paths must remain confined to the dist directory.

**Ask First:** Changing report schema names, introducing a larger serialization framework across all compiler crates, or relaxing zero-JS/wasm-first policy requires human approval.

**Never:** Do not accept textual marker matches as proof of a structured artifact. Do not introduce JS, browser tooling, or benchmark execution in this story. Do not rewrite compiler emitters unless needed to preserve existing behavior.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Happy path | Built `ProductCard` dist with valid `report.json` and artifacts | `wexc verify --strict <dist>` succeeds | N/A |
| Invalid report JSON | `report.json` is syntactically invalid | verify fails before checking markers | Error names `report.json` invalid JSON |
| Missing output field | `outputs.patch_plan` missing or not a string | verify fails before filesystem checks | Error names the missing/wrong field |
| Inconsistent wexload | `ProductCard.wexload.json` points to another `.wasm` | verify fails | Error shows actual and expected Wasm file |
| Marker false positive | Artifact contains text marker in the wrong location but lacks structured field/list | verify fails | Error names the artifact contract |

</frozen-after-approval>

## Code Map

- `crates/wexc/Cargo.toml` -- CLI dependencies; add JSON parser dependency scoped to CLI.
- `crates/wexc/src/main.rs` -- `verify` command, report/artifact validation helpers.
- `crates/wexc/tests/cli.rs` -- strict verify regression coverage for invalid and structured JSON cases.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/Cargo.toml` -- add `serde_json` dependency -- enables real JSON parsing in CLI gates.
- [x] `crates/wexc/src/main.rs` -- parse report/artifacts as `serde_json::Value` and replace manual extraction/contains helpers -- makes verify schema-aware.
- [x] `crates/wexc/tests/cli.rs` -- add negative tests for invalid report JSON and malformed structured artifacts -- prevents false-positive marker checks.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status -- keeps BMAD ledger current.

**Acceptance Criteria:**
- Given a valid built dist, when `wexc verify --strict <dist>` runs, then verification passes.
- Given syntactically invalid `report.json`, when `wexc verify` runs, then verification fails with an invalid JSON error.
- Given a required field exists only as unrelated text and not as structured JSON, when strict verify runs, then verification fails.
- Given an unsafe output path in report outputs, when strict verify runs, then verification fails before reading outside dist.
- Given `wasm_loading_manifest.wasm` differs from report output `wasm`, when strict verify runs, then verification fails with actual and expected values.

## Spec Change Log

- 2026-08-05: Implemented structured JSON verification with `serde_json::Value`, preserving existing report schema and zero-JS policy while removing marker-based proof for strict artifacts.

## Design Notes

The CLI should treat JSON values as the contract boundary. The compiler can keep manual string emitters for now because this story is about verification reliability, not serialization architecture.

## Verification

**Commands:**
- `cargo test -p wexc --test cli` -- expected: all CLI tests pass.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.

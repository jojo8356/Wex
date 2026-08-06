# 16-6 — Structured JSON Verify

Status: done
Date: 2026-08-05

## Intent

Harden `wexc verify` so report and strict artifact contracts are checked from parsed JSON values instead of text markers.

## Scope

- Added `serde_json` to the CLI crate.
- Parsed `report.json` before policy checks.
- Parsed strict artifacts before checking bindings, patch plan, and Wasm loading manifest consistency.
- Preserved zero-JS core checks, unsafe output path rejection, missing artifact rejection, and component/output consistency.
- Added regression tests for invalid report JSON, unsafe output paths, and marker false positives in bindings.

## Code Map

- `crates/wexc/Cargo.toml`
- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/spec-16-6-structured-json-verify.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Verification

- `cargo test -p wexc --test cli`

## Remaining Work

- Add golden snapshot files for inspect and generated artifacts.
- Add a real browser benchmark runner for loading/runtime evidence.

# 17-15 — Wasm Size Optimized Runtime Crate

Status: done
Date: 2026-08-05

## Intent

Reduce Wex post-FCP transfer by making generated Rust/Wasm runtime crates optimize for size.

## Scope

- Generated runtime crates now use:
  - `opt-level = "z"`
  - `lto = true`
  - `codegen-units = 1`
  - `panic = "abort"`
  - `strip = true`
- ProductCard `.wasm` dropped from `438` bytes to `127` bytes.
- Optimized real browser run archived under `_bmad-output/benchmark-runs/real-browser-size-opt-2026-08-05`.

## Key Result

Wex total browser transfer dropped from `5622` to `5311` bytes. Post-FCP transfer dropped from `1038` to `727` bytes.

## Verification

- `cargo test -p wex_compiler --test emit_wasm`
- Optimized browser archive passed `benchmark-browser-verify --min-runs 2 --require-traces --max-transfer-bytes 5500`.

---
title: '18-16 Browser Loader Exposes Wasm Exports To Host Adapter'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/18-15-browser-host-wasm-memory-keyed-payload-decoding.md'
---

<frozen-after-approval reason="human-owned intent -- do not modify unless human renegotiates">

## Intent

**Problem:** the benchmark/browser loader instantiates the component Wasm but discards the returned instance, so the browser host adapter cannot access `exports` or `exports.memory`. This blocks the real path from generated Wasm payloads into `dom_apply_keyed_list_patch`.

**Approach:** retain the instantiated Wasm exports in the browser harness, expose them on a Wex-owned global for diagnostics, and re-run adapter `init` with `wasmExports` after instantiation. Keep the adapter listener attach idempotent so re-init does not duplicate browser listeners.

## Boundaries & Constraints

**Always:** keep `application_js: false`; keep all loader JavaScript classified as benchmark/tooling host code; preserve lazy Wasm instantiation triggers; pass exports/memory to the existing host adapter init shape.

**Ask First:** adding a JS framework, changing generated Rust handler ABI, or making Wasm block first render.

**Never:** discard the Wasm instance, attach duplicate listeners after adapter re-init, or move keyed payload decoding out of the host adapter.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Streaming instantiate | browser supports `WebAssembly.instantiateStreaming` | loader stores `instance.exports`, exposes global exports, and re-inits adapter with exports | records `wasm_error` if instantiation fails |
| ArrayBuffer fallback | streaming unsupported | fallback stores the same exports shape | records `wasm_error` if instantiation fails |
| Adapter loaded before Wasm | lazy trigger loads host adapter first | post-instantiate `adapter.init({ wasmExports })` refreshes memory without duplicate listeners | listener attach remains idempotent |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- benchmark harness HTML/JS generation and Wasm instantiation flow.
- `crates/wexc/tests/cli.rs` -- harness artifact tests for lazy Wasm and host adapter integration.
- `_bmad-output/benchmark-runs/browser-loader-exposes-wasm-exports-to-host-adapter-2026-08-06/summary.json` -- proof archive.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- capture `WebAssembly.instantiate*` results and keep `wasmExports` -- make Wasm exports available after lazy instantiation.
- [x] `crates/wexc/src/main.rs` -- expose `window.__WEX_WASM_EXPORTS` and `window.__WEX_WASM_MEMORY`, then call adapter `init({ wasmExports })` after instantiation -- connect loader to host adapter memory source.
- [x] `crates/wexc/tests/cli.rs` -- assert benchmark harness includes the exports/memory bridge markers -- lock the browser contract.
- [x] BMAD artifacts -- archive verification outputs and mark story done -- keep traceability.

**Acceptance Criteria:**
- Given generated benchmark harness HTML, when inspected, then it contains `__WEX_WASM_EXPORTS`, `__WEX_WASM_MEMORY`, and passes `wasmExports` into adapter init.
- Given streaming and fallback instantiate code paths, both preserve exports from the returned instance shape.
- Given full workspace tests, no benchmark, runtime, compiler, or CLI behavior regresses.

## Verification

**Commands:**
- `cargo fmt` -- expected: formatting succeeds.
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness` -- expected: harness bridge assertions pass.
- `cargo test` -- expected: full workspace stays green.

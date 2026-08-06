---
title: '18-16 Browser Loader Exposes Wasm Exports To Host Adapter'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
baseline_commit: 'NO_VCS'
context:
  - '_bmad-output/implementation-artifacts/spec-18-16-browser-loader-exposes-wasm-exports-to-host-adapter.md'
  - '_bmad-output/benchmark-runs/browser-loader-exposes-wasm-exports-to-host-adapter-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned evidence -- do not modify unless rerunning benchmark">

## Intent

**Problem:** the browser harness instantiated Wasm but discarded the returned instance, leaving the host adapter without access to `exports` or `exports.memory`.

**Approach:** retain `wasmExports`, expose Wex-owned diagnostic globals, and re-run adapter `init({ wasmExports })` after lazy instantiation.

## Evidence Summary

Archived proof: `_bmad-output/benchmark-runs/browser-loader-exposes-wasm-exports-to-host-adapter-2026-08-06`.

| Field | Value |
|-------|-------|
| Core path | benchmark/browser loader -> host adapter init |
| Application JS | false |
| Wasm lazy trigger | preserved |
| Streaming path | stores `instantiated.instance.exports` |
| Fallback path | stores fallback instance exports |
| Export global | `window.__WEX_WASM_EXPORTS` |
| Memory global | `window.__WEX_WASM_MEMORY` |
| Adapter bridge | `adapter.init({ wasmExports })` |
| `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness` | pass |
| `cargo test` | pass |

## Interpretation

**Proved:** the browser harness no longer discards the Wasm instance. The host adapter can now receive exports/memory through its existing init contract after lazy Wasm instantiation.

**Tradeoff:** the adapter still has a `handler_dispatch` stub for invoking exported handlers by entrypoint id. The next story should resolve runtime compact dispatch entries to exported Wasm functions and call them after `wasm_ensure_ready`.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- benchmark harness lazy Wasm instantiate bridge.
- `crates/wexc/tests/cli.rs` -- harness bridge marker assertions.
- `_bmad-output/benchmark-runs/browser-loader-exposes-wasm-exports-to-host-adapter-2026-08-06/index.html.sample` -- generated harness sample.
- `_bmad-output/benchmark-runs/browser-loader-exposes-wasm-exports-to-host-adapter-2026-08-06/summary.json` -- proof summary.

## Tasks & Acceptance

**Execution:**
- [x] Capture streaming and fallback Wasm instantiation results.
- [x] Store `wasmExports` and expose `__WEX_WASM_EXPORTS` / `__WEX_WASM_MEMORY`.
- [x] Re-init host adapter with `wasmExports` after instantiation.
- [x] Archive verification and mark story done.

**Acceptance Criteria:**
- Given generated benchmark harness HTML, when inspected, then it contains `__WEX_WASM_EXPORTS`, `__WEX_WASM_MEMORY`, and passes `wasmExports` into adapter init.
- Given streaming and fallback instantiate code paths, both preserve exports from the returned instance shape.
- Given full workspace tests, no benchmark, runtime, compiler, or CLI behavior regresses.

## Verification

**Commands:**
- `cargo fmt --check`
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `cargo test`

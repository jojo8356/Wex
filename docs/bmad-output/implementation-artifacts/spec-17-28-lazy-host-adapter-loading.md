---
title: '17-28 Lazy Host Adapter Loading'
type: 'feature'
created: '2026-08-06'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-27-host-adapter-transfer-accounting.md'
  - '_bmad-output/benchmark-runs/lazy-host-adapter-loading-2026-08-06/summary.json'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** after `17-27`, the host adapter was measured correctly but still loaded in the initial path, adding 1409 bytes before interactivity was needed.

**Approach:** keep `ProductCard.host.js` generated and verified, but load it lazily from the benchmark harness on the same trigger that loads Wasm. Update benchmark-run accounting so initial transfer is HTML+CSS only, while host adapter and Wasm move to deferred interactivity transfer.

## Boundaries & Constraints

**Always:** `js_bytes` remains `0`; host adapter is still measured separately; total application transfer still includes the adapter; lazy trigger remains `pointerdown`, `focusin`, or `click`.

**Ask First:** installing Playwright or changing the adapter to a module format.

**Never:** do not remove strict verification for `ProductCard.host.js`; do not hide adapter bytes from total transfer.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- lazy host adapter loading in harness and benchmark-run transfer accounting.
- `crates/wexc/tests/cli.rs` -- benchmark-run and harness expectations.
- `crates/wex_compiler/tests/benchmark.rs` -- benchmark JSON fixture expectations.

## Tasks & Acceptance

**Execution:**
- [x] Remove initial `<script src="./ProductCard.host.js">` from Wex harness.
- [x] Load host adapter dynamically inside the first interaction trigger.
- [x] Add browser result metrics for host adapter download and lazy trigger.
- [x] Move host adapter bytes from initial transfer to deferred interactivity transfer.
- [x] Keep host adapter bytes in total application transfer.
- [x] Archive build, verify, benchmark-run and harness proof.

**Acceptance Criteria:**
- Given generated harness HTML, when inspected, then `ProductCard.host.js` is not a static script tag.
- Given first interaction trigger, when harness runs, then it calls `loadHostAdapter(trigger)` before Wasm instantiation.
- Given benchmark-run output, when inspected, then initial transfer is `412` bytes and deferred interactivity transfer is `1536` bytes.
- Given benchmark-run output, when inspected, then `js_bytes` is `0` and `host_adapter_js_bytes` is `1409`.

## Verification

**Commands:**
- `cargo test -p wex_compiler --test benchmark`
- `cargo test -p wexc --test cli`
- `wexc build --out _bmad-output/benchmark-runs/lazy-host-adapter-loading-2026-08-06/dist fixtures/ProductCard.wex`
- `wexc verify --strict _bmad-output/benchmark-runs/lazy-host-adapter-loading-2026-08-06/dist`
- `wexc benchmark-run --out _bmad-output/benchmark-runs/lazy-host-adapter-loading-2026-08-06/benchmark-run.json --max-js-bytes 0 --max-host-adapter-js-bytes 2000 --max-initial-requests 2 --max-deferred-interactivity-bytes 2000 _bmad-output/benchmark-runs/lazy-host-adapter-loading-2026-08-06/dist`

**Known Gap:**
- Browser Playwright run was attempted but not completed because `playwright` is not installed in the workspace.


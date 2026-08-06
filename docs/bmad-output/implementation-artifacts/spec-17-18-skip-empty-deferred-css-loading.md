---
title: '17-18 Skip Empty Deferred CSS Loading'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-17-application-transfer-ratio-gates.md'
  - '_bmad-output/benchmark-runs/real-browser-skip-empty-deferred-2026-08-05/browser-run.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** the browser benchmark harness always requested `ProductCard.deferred.css` after FCP, even when the generated deferred CSS artifact was empty. This made Wex pay a post-FCP network request that carried no application value.

**Approach:** keep copying the deferred CSS artifact for strict dist/report consistency, but only emit the runtime deferred CSS loader when the artifact contains non-whitespace content.

## Evidence Summary

Archived run: `_bmad-output/benchmark-runs/real-browser-skip-empty-deferred-2026-08-05`.

| Page | App JS | Requests | Critical requests | App transfer | App critical transfer | Post-FCP transfer |
|------|--------|----------|-------------------|--------------|-----------------------|-------------------|
| wex | false | 4 | 3 | 2161 | 1734 | 427 |
| manual-html-css | false | 3 | 3 | 1705 | 1705 | 0 |
| vanilla-js-minimal | true | 3 | 3 | 2075 | 2075 | 0 |
| react-hydrated-shell | true | 10 | 5 | 3473 | 3473 | 0 |
| svelte-compiled-shell | true | 3 | 3 | 2427 | 2427 | 0 |

Previous Wex app transfer from Story 17-16 was `2461` bytes. This change reduces it to `2161` bytes on the same ProductCard benchmark shape.

## Interpretation

**Proved:** Wex no longer spends a post-FCP request on an empty deferred CSS artifact in the generated benchmark harness. The app transfer ratio against vanilla improves from `1.186` to `1.041`, and Wex is now below Svelte total app transfer on the archived fixture.

**Still visible:** Wex remains slightly above vanilla total transfer because Wasm interactivity is still fetched after FCP. The next optimization should target the Wasm loader path or runtime/module packaging, not CSS.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- benchmark harness reads deferred CSS content and conditionally emits the loader.
- `crates/wexc/tests/cli.rs` -- harness test proves empty deferred CSS is not referenced by executable benchmark HTML.
- `_bmad-output/benchmark-runs/real-browser-skip-empty-deferred-2026-08-05/browser-run.json` -- real browser evidence.

## Tasks & Acceptance

**Execution:**
- [x] Detect empty deferred CSS during harness generation.
- [x] Omit the post-FCP `loadDeferredCss` function and call when the artifact is empty.
- [x] Preserve copied deferred CSS artifact and report consistency.
- [x] Verify on a real Playwright benchmark run.

**Acceptance Criteria:**
- Given `ProductCard.deferred.css` is empty, when `wexc benchmark-harness` writes `index.html`, then the HTML does not reference `ProductCard.deferred.css`.
- Given the same harness, when browser metrics run, then Wex app transfer is lower than the Story 17-16 archived baseline.
- Given strict application ratio gates, when the new archive is verified, then Wex passes against vanilla, React and Svelte.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- `node collect-browser-metrics.mjs --runs 2 --trace-dir traces > browser-run.json`
- `wexc benchmark-browser-verify --min-runs 2 --require-traces --max-application-transfer-bytes 2200 --max-application-transfer-ratio-to vanilla-js-minimal:1.05 --max-application-transfer-ratio-to react-hydrated-shell:0.65 --max-application-transfer-ratio-to svelte-compiled-shell:0.9 _bmad-output/benchmark-runs/real-browser-skip-empty-deferred-2026-08-05/browser-run.json`


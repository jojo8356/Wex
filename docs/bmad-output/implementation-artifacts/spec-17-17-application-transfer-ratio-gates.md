---
title: '17-17 Application Transfer Ratio Gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-16-application-total-transfer-accounting.md'
  - '_bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05/browser-run.json'
---

<frozen-after-approval reason="human-owned evidence — do not modify unless rerunning benchmark">

## Intent

**Problem:** raw transfer ratio gates compared Wex against baselines using all fetched bytes, including benchmark harness tooling. After Story 17-16, Wex exposes application-only transfer metrics, but the verifier could only enforce absolute budgets on them.

**Approach:** add ratio gates for application transfer and application critical transfer:

- `--max-application-transfer-ratio-to <baseline:ratio>`
- `--max-application-critical-transfer-ratio-to <baseline:ratio>`

These gates compare Wex against named baselines using the application-only metrics emitted by the real browser runner.

## Evidence Summary

Archived run: `_bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05`.

| Baseline | Wex app transfer ratio | Wex app critical ratio | Gate used |
|----------|------------------------|------------------------|-----------|
| vanilla-js-minimal | 1.186 | 0.836 | `<= 1.2`, `<= 0.9` |
| react-hydrated-shell | 0.709 | 0.499 | `<= 0.8`, `<= 0.6` |
| svelte-compiled-shell | 1.014 | 0.715 | `<= 1.05`, `<= 0.8` |

## Interpretation

**Proved:** Wex can now enforce comparative performance budgets on app-owned bytes, not benchmark-owned bytes. The critical loading path is already lighter than vanilla, React and Svelte on the archived ProductCard fixture.

**Still visible:** total application transfer is slightly heavier than vanilla and Svelte on this micro-fixture because the post-FCP Wasm loading path still costs bytes. This is now measurable as a ratio and can become the next optimization target.

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- CLI flag parsing and ratio verification.
- `crates/wexc/tests/cli.rs` -- positive and negative coverage for application ratio budgets.
- `_bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05/browser-run.json` -- real browser evidence used to verify the gates.

## Tasks & Acceptance

**Execution:**
- [x] Add `--max-application-transfer-ratio-to`.
- [x] Add `--max-application-critical-transfer-ratio-to`.
- [x] Compare Wex to named baselines using application-only metrics.
- [x] Reject budget violations with baseline-specific diagnostics.
- [x] Verify against the archived real browser run.

**Acceptance Criteria:**
- Given a browser benchmark run with application transfer metrics, when `--max-application-transfer-ratio-to vanilla-js-minimal:1.3` is used, then verification passes on the sample fixture.
- Given the same fixture, when `--max-application-transfer-ratio-to vanilla-js-minimal:1.0` is used, then verification fails and names the baseline.
- Given a browser benchmark run with application critical transfer metrics, when `--max-application-critical-transfer-ratio-to vanilla-js-minimal:0.8` is used, then verification passes on the sample fixture.
- Given the same fixture, when `--max-application-critical-transfer-ratio-to manual-html-css:0.5` is used, then verification fails and names the baseline.
- Given the archived real browser run, when strict ratios are applied against vanilla, React and Svelte, then verification passes.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_browser_verify`
- `wexc benchmark-browser-verify --min-runs 2 --require-traces --require-baseline manual-html-css --require-baseline vanilla-js-minimal --require-baseline react-hydrated-shell --require-baseline svelte-compiled-shell --max-application-transfer-ratio-to vanilla-js-minimal:1.2 --max-application-transfer-ratio-to react-hydrated-shell:0.8 --max-application-transfer-ratio-to svelte-compiled-shell:1.05 --max-application-critical-transfer-ratio-to vanilla-js-minimal:0.9 --max-application-critical-transfer-ratio-to react-hydrated-shell:0.6 --max-application-critical-transfer-ratio-to svelte-compiled-shell:0.8 _bmad-output/benchmark-runs/real-browser-app-transfer-2026-08-05/browser-run.json`


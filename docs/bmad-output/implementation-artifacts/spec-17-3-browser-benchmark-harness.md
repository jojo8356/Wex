---
title: '17-3 Browser Benchmark Harness'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-1-artifact-benchmark-runner.md'
  - '_bmad-output/implementation-artifacts/spec-17-2-benchmark-budget-gates.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Artifact-level benchmark reports prove transfer size and static runtime facts, but Wex still needs a browser-loadable harness before real FCP/LCP/CLS/long-task and Wasm instantiate measurements can be collected.

**Approach:** Add `wexc benchmark-harness --out <dir> <dist-dir>` to create a standalone browser harness from a built Wex dist. The harness copies the built artifacts, embeds the generated HTML fragment, links generated CSS, and adds a clearly marked measurement-only script using the Web Performance API.

## Boundaries & Constraints

**Always:** Benchmark tooling JS must be explicitly marked as tooling and reported as separate from Wex application/core JS. The harness must validate `report.json` and safe output paths before copying files. The generated page must not add external script dependencies.

**Ask First:** Adding Playwright, Chrome DevTools Protocol, or framework comparison fixtures belongs in a follow-up story.

**Never:** Do not introduce application JS or framework runtime into Wex output. Do not claim browser timing results until a browser actually runs the harness.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Valid dist | `wexc benchmark-harness --out harness dist` | Writes `index.html`, `benchmark-harness.json`, and copied artifacts | N/A |
| Unsafe report output | report output path escapes dist | command fails before copy | Existing safe path error |
| Browser support gap | Browser lacks a PerformanceObserver entry type | harness still loads and skips unsupported metric | Script catches observer setup failures |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- `benchmark-harness` CLI and HTML/manifest generation.
- `crates/wexc/tests/cli.rs` -- harness generation regression.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add `benchmark-harness --out <dir> <dist-dir>`.
- [x] `crates/wexc/src/main.rs` -- generate standalone HTML with Web Performance API instrumentation.
- [x] `crates/wexc/tests/cli.rs` -- verify harness files, copied artifacts, tooling marker, and no external app script.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given a valid ProductCard dist, when `benchmark-harness` runs, then `index.html` and `benchmark-harness.json` are written.
- Given the generated harness, when inspecting HTML, then it contains `data-wex-benchmark-tooling="true"` and no `<script src=...>`.
- Given the generated manifest, when inspected, then it declares `tooling_js:true` and `application_js:false`.

## Spec Change Log

- 2026-08-05: Implemented standalone browser benchmark harness generation.

## Verification

**Commands:**
- `cargo test -p wexc --test cli` -- expected: harness CLI test passes.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.

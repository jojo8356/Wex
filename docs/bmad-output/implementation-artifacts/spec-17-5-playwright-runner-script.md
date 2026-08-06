---
title: '17-5 Playwright Runner Script'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-3-browser-benchmark-harness.md'
  - '_bmad-output/implementation-artifacts/spec-17-4-benchmark-baseline-fixtures.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The browser harness is loadable, but users still need a repeatable way to collect browser metrics when Playwright/Chromium is available.

**Approach:** Add `--with-runner-script` to `wexc benchmark-harness`. The generated `collect-browser-metrics.mjs` serves the harness locally, launches Playwright Chromium, visits Wex and baseline pages from the manifest, and prints structured browser benchmark JSON.

## Boundaries & Constraints

**Always:** The runner script is benchmark tooling, not Wex application/core JS. It must fail with a clear install hint when Playwright is absent. It must serve `.wasm` as `application/wasm`.

**Ask First:** Adding npm dependencies, a package manager lockfile, or CI browser installation belongs in a separate story.

**Never:** Do not run browser timing claims in this environment unless a browser is actually available. Do not bundle the runner into Wex output.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Harness with runner | `benchmark-harness --with-runner-script` | Writes `collect-browser-metrics.mjs` and manifest runner metadata | N/A |
| Playwright missing | Running the generated script without Playwright | exits with code 2 and install hint | Clear stderr |
| Wasm served | Browser requests `.wasm` | local server sends `application/wasm` | N/A |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- runner flag, manifest metadata, generated script.
- `crates/wexc/tests/cli.rs` -- runner generation regression.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add `--with-runner-script`.
- [x] `crates/wexc/src/main.rs` -- generate `collect-browser-metrics.mjs`.
- [x] `crates/wexc/src/main.rs` -- include manifest runner metadata.
- [x] `crates/wexc/tests/cli.rs` -- verify runner content and classification.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given `--with-runner-script`, when harness generation succeeds, then `collect-browser-metrics.mjs` exists.
- Given the runner manifest, when inspected, then runner kind is `playwright` and `tooling_js:true`.
- Given the runner script, when inspected, then it imports Playwright dynamically and serves Wasm with `application/wasm`.

## Spec Change Log

- 2026-08-05: Implemented optional Playwright runner script generation.

## Verification

**Commands:**
- `cargo test -p wexc --test cli` -- expected: runner generation test passes.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.

---
title: '17-4 Benchmark Baseline Fixtures'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-3-browser-benchmark-harness.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** The browser harness can load Wex output, but meaningful performance work needs comparable baseline pages to measure what Wex wins or loses against.

**Approach:** Extend `wexc benchmark-harness` with `--with-baselines` to generate stable local baseline pages for `manual-html-css` and `vanilla-js-minimal`. Keep React/Svelte baselines out of this story because they require adding and maintaining an external JS framework toolchain.

## Boundaries & Constraints

**Always:** Baselines must be generated from the same Wex HTML fragment and CSS artifact so DOM/content differences do not pollute comparisons. The manual baseline must have no script. The vanilla baseline must explicitly mark its JS as baseline application JS.

**Ask First:** Adding React, Svelte, bundlers, npm lockfiles, or remote packages requires a separate decision.

**Never:** Do not treat baseline JS as Wex core JS. Do not add framework runtime dependencies in this story.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Harness with baselines | `wexc benchmark-harness --out harness --with-baselines dist` | Writes Wex harness plus two baseline pages and manifest entries | N/A |
| Manual baseline | Generated `manual-html-css/index.html` | Has no `<script>` and uses the same CSS/content | N/A |
| Vanilla baseline | Generated `vanilla-js-minimal/index.html` | Has minimal `addEventListener` JS marked as baseline application JS | N/A |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- `--with-baselines` flag and baseline HTML emitters.
- `crates/wexc/tests/cli.rs` -- harness baseline regression checks.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add `--with-baselines` parsing.
- [x] `crates/wexc/src/main.rs` -- generate manual HTML/CSS baseline.
- [x] `crates/wexc/src/main.rs` -- generate vanilla JS minimal baseline.
- [x] `crates/wexc/tests/cli.rs` -- verify baseline files and JS classification.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given `--with-baselines`, when harness generation succeeds, then manifest contains `manual-html-css` and `vanilla-js-minimal`.
- Given manual baseline output, when inspected, then it contains no `<script>`.
- Given vanilla baseline output, when inspected, then it contains `data-baseline-application-js="true"` and `addEventListener`.

## Spec Change Log

- 2026-08-05: Implemented baseline page generation for the browser benchmark harness.

## Verification

**Commands:**
- `cargo test -p wexc --test cli` -- expected: harness baseline test passes.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.

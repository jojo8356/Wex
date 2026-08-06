---
title: '17-8 Framework Browser Baselines'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
context:
  - '_bmad-output/implementation-artifacts/spec-17-7-browser-benchmark-baseline-ratio-gates.md'
  - '_bmad-output/planning-artifacts/research/technical-wex-runtime-loading-performance-research-2026-08-05.md'
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Wex can compare browser metrics against manual HTML/CSS and minimal vanilla JS, but the research benchmark also requires comparison against framework-style baselines to prove the advantage over JS-heavy hydration.

**Approach:** Add optional framework baselines to `wexc benchmark-harness` behind `--with-framework-baselines`, keeping default local baselines stable while enabling explicit React/Svelte comparisons.

## Boundaries & Constraints

**Always:** Framework baselines must be opt-in and marked as `application_js:true`. The Wex harness must remain `application_js:false`. The Playwright runner must discover framework baselines through the existing manifest path.

**Ask First:** Adding full framework project builds, npm dependency installation, or bundler pipelines belongs in later stories.

**Never:** Do not imply React/Svelte baselines are Wex core dependencies. Do not load framework baselines unless the user passes the explicit flag.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| Default baselines only | `--with-baselines` | manual HTML/CSS and vanilla JS pages are generated | N/A |
| Framework baselines requested | `--with-framework-baselines` | React hydrated shell and Svelte compiled shell pages are generated | N/A |
| Runner script requested | `--with-runner-script` plus framework baselines | manifest lists framework baselines; runner measures them automatically | N/A |
| Wex app JS invariant | framework baselines exist | Wex harness remains `application_js:false` | Existing verify command catches violations |

</frozen-after-approval>

## Code Map

- `crates/wexc/src/main.rs` -- CLI flag, manifest entries, React/Svelte baseline emitters.
- `crates/wexc/tests/cli.rs` -- harness generation regression coverage.
- `_bmad-output/implementation-artifacts/sprint-status.yaml` -- implementation tracking.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wexc/src/main.rs` -- add `--with-framework-baselines`.
- [x] `crates/wexc/src/main.rs` -- generate `baselines/react-hydrated-shell/index.html`.
- [x] `crates/wexc/src/main.rs` -- generate `baselines/svelte-compiled-shell/index.html`.
- [x] `crates/wexc/src/main.rs` -- include framework baselines in `benchmark-harness.json`.
- [x] `crates/wexc/tests/cli.rs` -- assert generated files and manifest entries.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add story status.

**Acceptance Criteria:**
- Given `benchmark-harness --with-framework-baselines`, when the command completes, then React and Svelte baseline HTML files exist.
- Given framework baselines are enabled with the runner script, when the runner reads the manifest, then it includes React and Svelte baseline entries in the measured pages.
- Given framework baselines are enabled, when Wex harness HTML is inspected, then it still declares tooling JS only and no application JS.

## Spec Change Log

- 2026-08-05: Implemented optional framework browser baselines for benchmark harness.

## Verification

**Commands:**
- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness` -- expected: harness generation test passes.
- Generate a harness and parse `benchmark-harness.json` with Node -- expected: manifest lists manual HTML/CSS, vanilla JS, React hydrated shell, and Svelte compiled shell.
- `cargo fmt && cargo test` -- expected: full workspace test suite passes.

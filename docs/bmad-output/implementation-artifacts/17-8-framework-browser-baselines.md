# 17-8 — Framework Browser Baselines

Status: done
Date: 2026-08-05

## Intent

Add opt-in browser benchmark baselines for framework-style hydration and compiled JavaScript so Wex can be compared against JS-heavy frontend approaches.

## Scope

- Added `wexc benchmark-harness --with-framework-baselines`.
- Generates `baselines/react-hydrated-shell/index.html`.
- Generates `baselines/svelte-compiled-shell/index.html`.
- Manifest entries mark both framework baselines as `application_js:true`.
- Existing Playwright runner automatically includes those baselines because it reads `benchmark-harness.json`.

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- Generated harness manifest parsed successfully with Node.

## Remaining Work

- Execute real Playwright/Chromium benchmark runs.
- Add full bundled framework baselines later if the project chooses to introduce npm fixtures.

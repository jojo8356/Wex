# 17-6 — Browser Benchmark Result Gates

Status: done
Date: 2026-08-05

## Intent

Validate browser benchmark JSON produced by the Playwright runner and fail CI on loading/runtime regressions.

## Scope

- Added `wexc benchmark-browser-verify`.
- Validates schema `wex.browser-benchmark-run.v1`.
- Requires a `wex` result with `application_js:false`.
- Supports budgets for FCP, LCP, CLS, long tasks, Wasm instantiate time, transfer bytes, and request count.
- Supports required baseline checks.
- Added synthetic browser result tests for pass/fail behavior.

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli`

## Remaining Work

- Execute real browser runs once Playwright/Chromium is installed.
- Add baseline delta budgets, such as Wex transfer <= vanilla transfer or Wex FCP <= React hydrated FCP.

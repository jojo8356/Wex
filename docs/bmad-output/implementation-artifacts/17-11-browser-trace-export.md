# 17-11 — Browser Trace Export

Status: done
Date: 2026-08-05

## Intent

Add opt-in trace artifacts so browser benchmark regressions can be explained, not only detected.

## Scope

- Generated Playwright runner supports `--trace-dir <dir>`.
- Uses Chrome DevTools protocol `Tracing.start` / `Tracing.end`.
- Writes one `.trace.json` file per page/run.
- Adds `trace_file` to raw sample metrics when tracing is active.
- Normal runs stay trace-free unless the option is passed.

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli benchmark_harness_command_writes_browser_harness`
- Generated harness script passed `node --check`.

## Remaining Work

- Execute real Playwright/Chromium runs and inspect trace output.
- Add automated trace summaries later if needed.

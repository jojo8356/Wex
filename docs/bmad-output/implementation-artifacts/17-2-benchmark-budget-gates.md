# 17-2 — Benchmark Budget Gates

Status: done
Date: 2026-08-05

## Intent

Make `benchmark-run` usable as a CI gate, not only as a reporting command.

## Scope

- Added budget flags to `wexc benchmark-run`.
- Validated budgets after metric collection and before output write.
- Added pass/fail CLI tests.

## Supported Budgets

- `--max-initial-transfer-bytes`
- `--max-js-bytes`
- `--max-host-boundary-calls`
- `--max-patch-ops`
- `--max-initial-requests`

## Code Map

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`

## Verification

- `cargo test -p wexc --test cli`

## Remaining Work

- Add browser timing budgets once the browser runner emits FCP/LCP/INP/long-task metrics.

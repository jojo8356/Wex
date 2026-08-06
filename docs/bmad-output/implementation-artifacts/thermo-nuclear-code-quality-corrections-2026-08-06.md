# Thermo-Nuclear Code Quality Corrections

Date: 2026-08-06

## Scope

Apply the `thermo-nuclear-code-quality-review` bar to the current Wex workspace: reduce giant files, remove avoidable mixed responsibilities, keep behavior stable, and verify with strict compiler/test gates.

## Corrections Applied

1. `wex_compiler::diagnostic`
   - Boxed large diagnostic string fields to avoid oversized `Result<_, Diagnostic>` errors.
   - Proof: workspace clippy passes with `-D warnings`.

2. `wex_compiler::report`
   - Replaced wide `plan_report(...)` argument list with `ReportInputs`.
   - Extracted report JSON serialization to `crates/wex_compiler/src/report/json.rs`.
   - `report/mod.rs` is now 809 lines.

3. `wex_compiler::emit_wasm`
   - Extracted Wasm plan JSON serialization to `emit_wasm/json.rs`.
   - Extracted Cargo/Wasm build execution to `emit_wasm/build.rs`.
   - `emit_wasm/mod.rs` is now 977 lines.

4. `wex_compiler::check`
   - Extracted type table, scalar alias checks, builtin type helpers, and `Option`/`Array` type helpers to `check/types.rs`.
   - `check/mod.rs` is now 842 lines.

5. `wex_compiler::syntax::parser`
   - Extracted fixture grammar parsing to `syntax/parser/fixture.rs`.
   - `syntax/parser.rs` is now 986 lines.

6. `wexc`
   - Extracted package manager logic to `wexc/src/package.rs`.
   - Extracted shared JSON path validation helpers to `wexc/src/json_path.rs`.
   - Extracted shared JSON escaping to `wexc/src/json_escape.rs`.
   - Extracted report JSON invariant validation to `wexc/src/report_verify.rs`.
   - Extracted strict verify orchestration and artifact consistency checks to `wexc/src/verify.rs`.
   - Extracted benchmark plan/run logic to `wexc/src/benchmark_run.rs`.
   - Extracted browser benchmark verification to `wexc/src/benchmark_browser_verify.rs`.
   - Extracted benchmark harness generation to `wexc/src/benchmark_harness.rs`.
   - Extracted generated benchmark runner scripts to `wexc/src/benchmark_runner_scripts.rs`.
   - Extracted project routing/build orchestration to `wexc/src/build_project.rs`.
   - Added a host adapter anti-reload regression test for data-change DOM behavior.
   - `wexc/src/main.rs` is now 881 lines.

7. `wexc` CLI tests
   - Sharded the 3223-line `wexc/tests/cli.rs` integration test into domain files:
     - `cli_core.rs`
     - `cli_package.rs`
     - `cli_build.rs`
     - `cli_build_project.rs`
     - `cli_inspect.rs`
     - `cli_verify.rs`
     - `cli_benchmark.rs`
   - Extracted common fixture/temp/sample helpers to `wexc/tests/support/mod.rs`.
   - Deleted the original giant `cli.rs`.

## Current Size Audit

Largest current Rust files:

| File | Lines | Status |
|---|---:|---|
| `crates/wex_compiler/src/syntax/parser.rs` | 986 | Corrected below 1000 |
| `crates/wex_compiler/src/emit_wasm/mod.rs` | 977 | Corrected below 1000 |
| `crates/wexc/src/verify.rs` | 972 | Corrected below 1000 |
| `crates/wexc/src/main.rs` | 881 | Corrected below 1000 |
| `crates/wexc/tests/cli_benchmark.rs` | 780 | Corrected below 1000 |
| `crates/wexc/src/build_project.rs` | 769 | Corrected below 1000 |
| `crates/wex_compiler/src/check/mod.rs` | 842 | Corrected below 1000 |
| `crates/wex_compiler/src/report/mod.rs` | 809 | Corrected below 1000 |

## Verification

Commands run:

```bash
cargo test -p wex_compiler --test report
cargo test -p wex_compiler --test emit_wasm
cargo test -p wex_compiler --test check
cargo test -p wex_compiler --test parser
cargo test -p wexc --test cli verify_
cargo test -p wexc --test cli benchmark_browser_verify_rejects_missing_host_adapter_dom_patch
cargo test -p wexc
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```

Result:

- `cargo clippy --workspace --all-targets -- -D warnings` passed.
- `cargo test --workspace` passed.
- Targeted report, Wasm, checker, parser, verify, browser benchmark, benchmark harness, build-project, and package-level CLI checks passed.

## Completion Audit

The objective is complete for the current thermo-nuclear correction scope.

Evidence:

1. No Rust source or Rust test file in `crates/` is above 1000 lines after the final size audit.
2. `wexc/src/main.rs` no longer owns verify, package, benchmark, benchmark browser verification, benchmark harness, runner scripts, project routing/build, JSON path, or JSON escaping responsibilities.
3. The old 3223-line `wexc/tests/cli.rs` no longer exists; CLI tests are sharded by command domain.
4. `cargo clippy --workspace --all-targets -- -D warnings` passes.
5. `cargo test --workspace` passes.

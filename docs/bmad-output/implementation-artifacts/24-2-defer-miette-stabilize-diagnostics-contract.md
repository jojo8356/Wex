# 24-2 — Defer Miette And Stabilize Diagnostics Contract

Date: 2026-08-06

## Decision

Defer `miette` until Wex diagnostics v1 is stable.

Reason: `miette` is useful as a reporting/rendering layer, but Wex first needs its own compiler diagnostic contract for CLI tooling, CI, AI agents, and future LSP/editor integration.

## Research

Research note:

- `_bmad-output/planning-artifacts/research/technical-wex-diagnostics-miette-deferral-research-2026-08-06.md`

Primary sources:

- https://docs.rs/miette
- https://docs.rs/miette/latest/miette/derive.Diagnostic.html
- https://doc.rust-lang.org/rustc/json.html
- https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/
- https://docs.rs/ariadne/latest/ariadne/

## Implementation

Changed:

- `crates/wex_compiler/src/diagnostic.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/Cargo.toml`
- `crates/wex_compiler/tests/check.rs`
- `crates/wexc/tests/cli.rs`

Added:

- `DIAGNOSTIC_SCHEMA_VERSION = "wex.diagnostic.v1"`
- `Diagnostic::to_json_string()`
- `Diagnostic::to_cli_string()` now delegates to the JSON v1 contract.
- CLI regressions parse parser/checker/file diagnostics as JSON values.
- Dependency guard confirms `miette` is absent from `Cargo.lock` until this decision is explicitly revisited.
- Schema boundary diagnostics now depend on `wex.schema-boundary.v1`, so `miette` also stays deferred until schema IDs, check IDs and path reporting are stable.
- Structured span output:
  - `null` when no span exists.
  - `{ "start": N, "end": N }` when a span exists.
- Tests that parse JSON instead of checking only substrings.

## Diagnostic JSON v1 Contract

Required fields:

- `schema_version`
- `code`
- `severity`
- `message`
- `span`
- `contract`
- `cause`
- `hint`

`span` is either `null` or an object with:

- `start`
- `end`

## Dependency Boundary

No `miette` dependency added.

`serde_json` was added only as a `dev-dependency` for `wex_compiler` tests, because production `wex_compiler` still keeps the diagnostic JSON emitter dependency-free.

## Verification

Passed:

```bash
cargo fmt
cargo test -p wex_compiler --test check blocking_diagnostic_is_ai_ready
cargo test -p wexc --test cli structured_diagnostic
cargo test -p wexc --test cli miette_stays_deferred_from_workspace_dependencies
cargo test --workspace
```

## Exit Criteria Before Reconsidering Miette

Do not adopt `miette` until:

- Wex diagnostic JSON v1 survives at least parser, checker, CLI, and build-project scenarios.
- `wex.schema-boundary.v1` survives runtime-boundary schema/check/path scenarios.
- The future LSP adapter can map Wex diagnostic JSON to LSP diagnostics without losing fields.
- Pretty terminal output is explicitly a renderer mode, not the compiler's diagnostic model.
- Snapshot tests prove rendered output can change without breaking tooling JSON.

## Recommendation

Status: **Defer / Wrap later**.

Next step: add `--diagnostic-format json|human` only after the CLI argument parser is migrated to `clap`, so output-mode semantics are not mixed with the current hand-written parser.

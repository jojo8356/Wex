---
title: 'Epic 6: Capability tables and standards gates'
type: 'feature'
created: '2026-08-05'
status: 'done'
review_loop_iteration: 0
baseline_commit: NO_VCS
context:
  - _bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md
  - _bmad-output/planning-artifacts/research/technical-compiler-norms-benchmark-research-2026-08-05.md
---

<frozen-after-approval reason="human-owned intent — do not modify unless human renegotiates">

## Intent

**Problem:** Wex report already names capability tables, but the compiler has no inspectable source of truth for HTML, CSS, Web API bindings, browser baseline, or unsupported feature gates.

**Approach:** Add versioned JSON capability tables plus matching Rust static maps, wire them into `ReportPlan`, and make policy validation fail when a core feature is unsupported without an explicit non-JS fallback.

## Boundaries & Constraints

**Always:** Keep zero JS core. Keep JSON deterministic and dependency-free. Every capability table must exist as both inspectable JSON text and Rust lookup data. Unsupported core features must fail policy unless their strategy is `rejected` or a non-JS approved fallback.

**Ask First:** Only ask before adding external crates, changing the report schema version, or introducing a JS fallback as core.

**Never:** Do not add `serde` yet. Do not treat capability checks as string-only JSON tests. Do not silently accept unknown browser/Web API features.

## I/O & Edge-Case Matrix

| Scenario | Input / State | Expected Output / Behavior | Error Handling |
|----------|--------------|---------------------------|----------------|
| HAPPY_PATH | ProductCard report | report contains capability table versions and baseline | policy passes |
| UNSUPPORTED_FEATURE | feature strategy `unsupported` | policy fails | structured `ReportPolicyError` |
| OPTIONAL_JS_CORE | feature strategy `optional_javascript` marked core | policy fails | structured `ReportPolicyError` |
| UNKNOWN_BINDING | binding not in `web_api_bindings.v1` | policy fails | structured `ReportPolicyError` |

</frozen-after-approval>

## Code Map

- `crates/wex_compiler/src/capabilities/mod.rs` -- new capability source of truth: JSON text and Rust lookups.
- `crates/wex_compiler/src/report/mod.rs` -- report integration and policy gates.
- `crates/wex_compiler/src/bindings/mod.rs` -- binding names already generated and allowlisted.
- `crates/wex_compiler/tests/capabilities.rs` -- capability table tests.
- `crates/wex_compiler/tests/report.rs` -- report JSON assertions.
- `crates/wex_compiler/tests/e2e_product_card.rs` -- policy gate e2e tests.

## Tasks & Acceptance

**Execution:**
- [x] `crates/wex_compiler/src/capabilities/mod.rs` -- add capability tables and lookup helpers -- make standards data explicit.
- [x] `crates/wex_compiler/src/lib.rs` -- export capability APIs -- make them testable and usable by report policy.
- [x] `crates/wex_compiler/src/report/mod.rs` -- include baseline details and validate feature/binding support -- enforce standards gates.
- [x] `crates/wex_compiler/tests/capabilities.rs` -- test JSON and Rust maps stay aligned -- prevent drift.
- [x] `crates/wex_compiler/tests/report.rs` and `crates/wex_compiler/tests/e2e_product_card.rs` -- test report and policy failures -- prove CI behavior.
- [x] `_bmad-output/implementation-artifacts/sprint-status.yaml` -- add Epic 6 stories -- keep BMAD tracking coherent.

**Acceptance Criteria:**
- Given ProductCard compiles, when report JSON is emitted, then it includes `html_capabilities.v1`, `css_capabilities.v1`, `web_api_bindings.v1`, `browser_baseline.v1`, and baseline details.
- Given capability table JSON is inspected, when Rust lookup APIs are used, then table names and supported features agree.
- Given a report has unsupported core feature strategy, when policy validation runs, then it fails.
- Given a report references a binding absent from `web_api_bindings.v1`, when policy validation runs, then it fails.
- Given a core feature uses `optional_javascript`, when policy validation runs, then it fails.

## Design Notes

MVP capability tables are intentionally narrow:

```text
html: article, img, div, button, a
css: display, gap, opacity
web_api_bindings: click.event, listener.attach, listener.detach, dom.handle, component.unmount
browser_baseline: modern_evergreen
```

This is enough to validate current compiler behavior without pretending Wex supports the whole platform.

## Verification

**Commands:**
- `cargo fmt --check` -- passed.
- `cargo check` -- passed.
- `cargo test` -- passed.

## Dev Agent Record

### Agent Model Used

GPT-5 Codex

### Debug Log References

- `cargo test -p wex_compiler --test capabilities`
- `cargo test -p wex_compiler --test report`
- `cargo test -p wex_compiler --test e2e_product_card`
- `cargo fmt --check`
- `cargo check`
- `cargo test`

### Completion Notes List

- Added `capabilities` as the compiler-owned source of truth for MVP HTML, CSS, Web API binding and browser baseline capabilities.
- Report generation now emits capability table versions and concrete `baseline` requirements.
- Report policy now rejects unknown Web API bindings, unsupported feature strategies, and `optional_javascript` in the core path.
- Tests cover JSON table inspection, Rust lookup maps, report serialization, and failing policy gates.

### File List

- `crates/wex_compiler/src/capabilities/mod.rs`
- `crates/wex_compiler/src/lib.rs`
- `crates/wex_compiler/src/report/mod.rs`
- `crates/wex_compiler/tests/capabilities.rs`
- `crates/wex_compiler/tests/report.rs`
- `crates/wex_compiler/tests/e2e_product_card.rs`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`
- `_bmad-output/implementation-artifacts/spec-epic-6-capability-tables-and-standards-gates.md`
- `_bmad-output/planning-artifacts/architecture/architecture-Wex-2026-08-05/ARCHITECTURE-SPINE.md`

## Senior Developer Review

### Review Date

2026-08-05

### Reviewer

GPT-5 Codex

### Findings

No blocking findings.

### Review Notes

- The capability source of truth is intentionally narrow and deterministic for the MVP.
- `optional_javascript` remains available as a documented outside-core concept, but cannot pass the current core policy gate.
- Unknown Web API bindings fail closed through the report policy, matching AD-27 and AD-29.

## Change Log

- 2026-08-05: Epic 6 spec created, implemented, validated and passed to `done`.

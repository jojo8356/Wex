---
stepsCompleted: [research, benchmark, recommendation]
inputDocuments:
  - _bmad-output/implementation-artifacts/library-refactor-advisor-audit-2026-08-06.md
workflowType: 'research'
lastStep: 3
research_type: 'technical'
research_topic: 'Wex diagnostics contract and miette deferral'
research_goals: 'Decide whether Wex should adopt miette now, and define the stable diagnostic contract required before any renderer dependency is introduced.'
user_name: 'Jojokes'
date: '2026-08-06'
web_research_enabled: true
source_verification: true
---

# Research Report: Wex Diagnostics Contract And Miette Deferral

**Date:** 2026-08-06
**Author:** Jojokes
**Research Type:** technical

---

## Research Overview

This research checks whether Wex should adopt `miette` now for diagnostics, or defer it until the Wex diagnostic contract is stable.

Method:
- Inspect current Wex diagnostics implementation and tests.
- Compare against current public diagnostic patterns from `miette`, `rustc`, LSP, and `ariadne`.
- Apply the decision in code with a small, testable change.

## Sources

- `miette` official docs: https://docs.rs/miette
- `miette` derive docs: https://docs.rs/miette/latest/miette/derive.Diagnostic.html
- `rustc` JSON output docs: https://doc.rust-lang.org/rustc/json.html
- LSP 3.17 diagnostics spec: https://microsoft.github.io/language-server-protocol/specifications/lsp/3.17/specification/
- `ariadne` official docs: https://docs.rs/ariadne/latest/ariadne/

## Findings

`miette` is a good reporting library, not a language diagnostic contract.

It provides traits, derive macros, source spans, report handlers, help text, labels, URLs, and pretty rendering. That is useful when a language already knows which diagnostic data is stable.

`rustc` separates machine-readable diagnostics from human presentation.

The `rustc --error-format=json` model establishes a strong precedent: tooling needs a stable JSON shape, emitted as parseable messages. Wex needs the same class of contract before adopting a pretty renderer.

LSP diagnostics reinforce the same boundary.

Editors care about fields such as severity, range/span, code, source, message, and related information. If Wex adopts a renderer too early, it risks optimizing CLI output before the editor/tooling protocol is fixed.

`ariadne` is similar to `miette` in this decision.

It can help with pretty compiler output later, but it still does not replace the need for Wex-owned diagnostic codes, schema versioning, severity semantics, and span rules.

## Wex Current State

Current core:
- `crates/wex_compiler/src/diagnostic.rs`
- `DiagnosticCode` already has stable `WEX...` identifiers.
- `Diagnostic` already carries severity, message, optional `SourceSpan`, contract, cause, and hint.
- CLI prints diagnostics through `wexc`.

Gap before this implementation:
- The CLI output was JSON-like, but `span` was a string.
- There was no explicit diagnostic schema version.
- Tests checked substrings instead of fully validating the JSON contract.

## Recommendation

Decision: **Defer `miette`**.

Adoption condition:
- Wex diagnostic JSON v1 is stable.
- CLI, test runners, and future LSP adapter consume Wex diagnostics through Wex-owned structs/schema.
- Pretty reporting is proven as a renderer-only adapter.
- No compiler/runtime behavior depends on `miette` types.

Allowed future shape:
- `wex_compiler`: owns `Diagnostic`, `DiagnosticCode`, `DIAGNOSTIC_SCHEMA_VERSION`.
- `wexc`: emits Wex diagnostic JSON lines for tooling.
- optional future crate or feature: maps Wex diagnostics into `miette` for terminal presentation.

Disallowed now:
- Adding `miette` to `wex_compiler` core types.
- Replacing Wex diagnostic codes with `miette` metadata.
- Making CLI parsing/tests depend on rendered pretty text.

## Applied Stabilization

The implementation added:
- `DIAGNOSTIC_SCHEMA_VERSION = "wex.diagnostic.v1"`.
- Structured diagnostic JSON output.
- `span: null` when absent.
- `span: { "start": N, "end": N }` when present.
- Tests that parse diagnostic JSON instead of matching fragments.

## Diagnostic JSON v1

Required fields:

```json
{
  "schema_version": "wex.diagnostic.v1",
  "code": "WEX0502_MISSING_INTERACTIVE_NAME",
  "severity": "error",
  "message": "Contrôle interactif `button` sans nom accessible.",
  "span": { "start": 37, "end": 45 },
  "contract": "interactive_names",
  "cause": "Le contrôle n'a ni texte lisible ni attribut `aria-label`.",
  "hint": "Ajoute du texte visible ou `button(aria-label: \"action\")`."
}
```

## Final Decision

`miette` remains deferred.

Wex now has the minimum stable diagnostic contract required to evaluate `miette` later as a presentation adapter, not as the source of truth.

# Library Refactor Advisor Audit - Wex

Date: 2026-08-06
Agent: `bmad-agent-library-refactor-advisor`

## Stack Read

Wex is currently a small Rust-first workspace with a deliberately low dependency surface.

- Rust workspace crates:
  - `wexc`: CLI, project build, verify, benchmarks, package manager.
  - `wex_compiler`: language pipeline, parser, checker, IRs, HTML/CSS/Wasm/report emitters.
  - `wex_runtime_wasm`: runtime engine and host ABI logic.
  - `wex_test_support`: test helpers.
- Browser benchmark tooling:
  - `package.json` with Playwright only.
- Current Rust dependency graph:
  - `wexc -> serde_json -> itoa, memchr, serde_core, zmij`
  - `wexc -> wex_compiler`
  - `wex_compiler`, `wex_runtime_wasm`, `wex_test_support` have no normal external dependencies.

This matches the product constraint: Wex core remains Rust/Wasm-first, with no JavaScript runtime dependency in the language core.

## Custom-Code Hotspots

| Rank | Zone | Evidence | Risk |
| --- | --- | --- | --- |
| 1 | `crates/wexc/src/main.rs` | 5,783 LOC | CLI, benchmark harnesses, project routing, package manager, verification and manual JSON live in one file. High change-conflict and review risk. |
| 2 | Manual JSON emitters | `rg` found 971 JSON/manual parse/string-push related occurrences across `crates/` | Escaping bugs, invalid JSON risk, high maintenance burden. |
| 3 | CLI parsing | At least 8 hand-written `while index < args.len()` parsers in `wexc` | Argument edge cases, help text drift, inconsistent UX. |
| 4 | `crates/wex_compiler/src/report/mod.rs` | 1,354 LOC | Report schema and policy gates are central and JSON-heavy. |
| 5 | `crates/wex_compiler/src/emit_wasm/mod.rs` | 1,158 LOC | Generated Rust source, Wasm build orchestration, keyed-list/state ABI logic. High value but core differentiator. |
| 6 | `crates/wex_compiler/src/syntax/parser.rs` | 988 LOC | Hand-written language parser. High complexity, but currently core product control. |
| 7 | `crates/wex_runtime_wasm/src/lib.rs` | 774 LOC | Runtime state/diff/host logic. Core runtime surface; avoid casual dependencies. |

## Candidate Libraries

Sources checked:

- clap docs: `https://docs.rs/clap`
- clap derive docs: `https://docs.rs/clap/latest/clap/_derive/index.html`
- Serde docs: `https://serde.rs/`
- Serde derive docs: `https://serde.rs/derive.html`
- miette docs: `https://docs.rs/miette`
- camino docs: `https://docs.rs/camino`

| Candidate | Use | Fit | Cost | Recommendation |
| --- | --- | --- | --- | --- |
| `serde` derive | Replace manual JSON emitters/parsers for manifests, lockfiles, reports, inspect JSON. | Strong. Serde is the Rust standard for serialization and already indirectly present through `serde_json`. | Adds derive/proc-macro dependency where used; build-time cost, no browser runtime cost. | **Adopt in `wexc` first; Trial in `wex_compiler`.** |
| `clap` | Replace hand-written CLI parsing and help strings. | Strong for `wexc`, especially with many subcommands and flags. | Adds CLI-only dependency and compile cost; no Wex runtime/browser cost. | **Trial.** Start with one subcommand group. |
| `miette` | Rich diagnostics for CLI/library errors. | Medium. Wex already has structured diagnostics with WEX codes. | Could disturb carefully controlled diagnostics and snapshots. | **Defer / Wrap later.** Keep Wex diagnostic model. |
| `camino` | UTF-8 path handling for config/report artifact paths. | Medium. Useful for JSON/report paths and avoiding lossy conversions. | Path migration touches broad APIs; not urgent. | **Defer.** Use if path handling keeps growing. |
| Parser generators / parser combinators | Replace hand parser. | Weak for now. Parser is core language design and diagnostics are product-specific. | High migration risk, possible worse diagnostics and less control. | **Keep custom.** Revisit after grammar stabilizes. |

## Gain / Cost Estimate

| Area | Estimate | Evidence |
| --- | --- | --- |
| code removed | 300-900 LOC short term, mostly `wexc` JSON/CLI helpers; more later if report JSON moves to Serde. | `wexc/src/main.rs` 5,783 LOC; 971 JSON/manual parse references. |
| bugs reduced | High for JSON escaping/schema drift; medium for CLI edge cases. | Multiple duplicated escape helpers and manual object/string builders. |
| dev speed | High for adding new CLI flags/scripts/project config fields. | New commands currently require manual parse loops and usage strings. |
| runtime speed | Mostly no change. | Candidates affect CLI/build tooling, not browser runtime. |
| loading speed | No direct change. | No JS/browser dependency added. |
| dependency cost | `serde`: low/medium; `clap`: medium; `miette`: medium; `camino`: low/medium. | `cargo tree` is currently tiny, so every addition is visible. |
| security cost | Low for `serde`; medium for `clap`/`miette` due transitive size; low for `camino`. | Needs normal cargo advisory check before adoption. |

## Refactor Test

No production code was changed in this audit.

Recommended first contained refactor:

- Target: `wexc` package/project config JSON only, not compiler core.
- Change:
  - Add `serde = { version = "1", features = ["derive"] }` to `crates/wexc`.
  - Derive `Serialize` / `Deserialize` for `WexPackageManifest`, `LockedPackage`, and project-report structs.
  - Replace manual emitters:
    - `emit_wex_manifest_json`
    - `emit_wex_lock_json`
    - `emit_locked_package_json`
    - `emit_dependency_projection_json`
    - optionally `emit_project_report_json`
  - Keep output schema tests stable.
- Expected risk: low, because this is CLI/package-manager JSON, not runtime/browser artifact logic.

Second contained refactor:

- Target: `wexc` command parsing.
- Change:
  - Introduce `clap` for `init`, `add`, `install`, `run` only.
  - Leave `build`, `verify`, `benchmark-*` hand-written until the pattern is proven.
- Expected risk: medium, because CLI help/error text may change.

## Verification Run

Commands run:

- `cargo metadata --no-deps --format-version 1`
- `cargo tree --edges normal`
- `cargo test -p wexc --test cli package_`
- `cargo test -p wexc --test cli build_project_file_system_routing`
- `cargo test -p wexc --test cli build_project_next_convention_maps_page_files_to_parent_routes`
- `cargo test -p wexc --test cli build_project_config_writes_multiple_complete_route_pages`
- `cargo test -p wex_compiler --test report --test benchmark --test emit_html --test patch_plan`

All targeted verification commands passed after correcting one invalid Cargo invocation.

## Findings

### 1. Trial `serde` derive in `wexc` first

Status: **Trial**

The best immediate improvement is replacing manual JSON construction in the CLI/package-manager/project-report layer. This removes risk without touching browser runtime or compiler internals. Serde is mature, already adjacent through `serde_json`, and has direct derive support.

### 2. Trial `clap` for new package-manager commands

Status: **Trial**

`wexc` has enough subcommands and flags that hand parsing is now carrying real maintenance cost. Start with `init/add/install/run`, because those are newly added and isolated. If tests stay stable, migrate `build-project`, then benchmarks.

### 3. Keep parser custom for now

Status: **Keep custom**

The parser is core to Wex's syntax and AI-ready diagnostics. Replacing it before the grammar stabilizes would create migration risk without enough immediate payoff.

### 4. Keep runtime/diff/ABI custom

Status: **Keep custom**

`wex_runtime_wasm` and generated Wasm ABI logic are product differentiators. Mature libraries can help with testing or serialization later, but not as a wholesale replacement.

### 5. Defer `miette`

Status: **Defer**

Diagnostics are already structured around WEX codes and French/AI-ready guidance. `miette` may be useful as a rendering layer later, but not before diagnostics contracts settle.

## Recommendation

Adopt a dependency policy:

1. Tooling/CLI dependencies are allowed when they reduce code and do not affect browser runtime.
2. Compiler/runtime dependencies require stronger proof because Wex's product value is control, performance and Wasm-first output.
3. Every new dependency must include:
   - scoped refactor test
   - targeted tests
   - `cargo tree --edges normal` before/after
   - loading/runtime impact statement

Next implementation story should be:

**Epic 24: Reduce Wex CLI Package/Project JSON Homemade Code With Serde**

Acceptance:

- `wexc` package manifest and lockfile use typed Serde models.
- Existing package-manager tests pass unchanged or with schema-equivalent assertions.
- `cargo tree --edges normal` before/after is recorded.
- No Wex compiler/runtime browser artifact depends on JavaScript or a JS framework.

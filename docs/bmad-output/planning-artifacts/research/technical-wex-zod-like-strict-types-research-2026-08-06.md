# Technical Research — Wex Zod-Like Strict Types

Date: 2026-08-06

## Research Question

How should Wex implement strict schema-like types inspired by Zod while staying Rust-first, Wasm-first, and independent from JavaScript in the language core?

## Sources

- Zod core schemas: https://github.com/colinhacks/zod/blob/main/packages/zod/src/v4/core/schemas.ts
- Zod core checks: https://github.com/colinhacks/zod/blob/main/packages/zod/src/v4/core/checks.ts
- Zod core parse: https://github.com/colinhacks/zod/blob/main/packages/zod/src/v4/core/parse.ts
- Zod core errors: https://github.com/colinhacks/zod/blob/main/packages/zod/src/v4/core/errors.ts
- Zod Core docs: https://zod.dev/packages/core
- Zod v4 docs: https://zod.dev/v4
- Zod JSON Schema docs: https://zod.dev/json-schema
- Rust regex docs: https://docs.rs/regex

## Observations

Zod's useful architecture is not the JavaScript implementation itself. The useful part for Wex is the shape:

- A schema is explicit metadata, not only a loose runtime predicate.
- Parsing and validation are staged: base type first, checks after.
- Checks are attached to schemas and can be represented as data.
- Validation emits structured issues with a path, code and message.
- Tooling can inspect schemas and convert them to other formats.

For Wex, copying Zod as a dependency would violate the product direction: no JavaScript in the language core, Rust-first compiler/runtime, and browser output that stays lighter than framework hydration. The right move is to reuse the algorithmic model, not the library.

## Benchmark Of Options

| Option | Runtime cost | Loading cost | Dev speed | Fit with Wex |
| --- | --- | --- | --- | --- |
| Depend on Zod in generated JS | high for Wex goals | adds JS payload | fast initially | rejected: JS core dependency |
| Generate JS validators from Wex types | medium | adds generated JS | medium | rejected for core; possible extension output only |
| Rust compiler validates compile-time data | zero browser cost | zero browser cost | medium | recommended MVP |
| Rust/Wasm runtime validates external inputs only when declared | opt-in | opt-in Wasm code size | medium | recommended after MVP |
| Export JSON Schema for tooling/API bridges | zero runtime if inspect-only | zero runtime | medium | recommended as story 25-4 |

## Recommendation

Implement Wex-owned schema metadata in Rust:

1. Parse Wex type declarations into object schemas and scalar aliases.
2. Attach checks as typed metadata.
3. Validate aliases during the checker pass.
4. Validate fixtures at compile time.
5. Emit schema inspect JSON later for tools and AI.
6. Generate compact Rust/Wasm validators only for runtime boundaries that explicitly need them.

This gives Wex the ergonomic strength of Zod while preserving the Wex performance contract: HTML/CSS first, Wasm for interactivity, no JS language core.

## MVP Scope

Delivered first:

- `type ProductId = String @pattern("prod_[0-9]+")`
- `String @minLength(n)` / `String @maxLength(n)`
- `Int @min(n)` / `Int @max(n)`
- object vs alias schemas in AST, HIR and name graph
- compile-time fixture validation
- strict object fixture fields
- recursive object fixture validation
- `Array<T>` fixture literal validation
- structured diagnostics for invalid checks and fixture schema failures
- stable `wex.schemas.v1` inspection JSON for tooling
- `@literal(...)` exact scalar value domains
- `@oneOf(...)` scalar literal unions/enums

Delivered runtime boundary:

- stable `wex.schema-boundary.v1` inspection JSON for Rust/Wasm-owned runtime validation metadata
- compact schema IDs and check IDs for future runtime validators
- explicit `js_validation_core: false`
- explicit `wasm_required_by_default: false` so compile-time validation adds no browser loading cost
- `miette` remains deferred until the Wex diagnostic JSON and schema-boundary diagnostic contract are stable

## Tooling Contract Added

Zod v4 exposes metadata registries and JSON Schema conversion so tools can consume schemas as data. Wex now mirrors that principle with a Wex-native inspect format:

```bash
wexc inspect --emit schemas input.wex
```

The output is `wex.schemas.v1` and includes source path, object strictness, required fields, scalar aliases, checks, typed check arguments and spans. This is intentionally not JSON Schema yet: it preserves Wex-native type names and checks first. A later exporter can map this graph to JSON Schema/OpenAPI when the Wex schema model is richer.

## Scalar Check Algorithm Added

Wex follows the staged Zod-like algorithm:

1. Resolve the alias base type.
2. Validate that each check is compatible with that base type.
3. Validate check arguments, including non-negative lengths and compilable Rust regex patterns.
4. Validate fixture primitive type.
5. Apply checks in declaration order.

Supported now:

- `String @pattern("...")`
- `String @minLength(n)`
- `String @maxLength(n)`
- `Int @min(n)`
- `Int @max(n)`

This still adds zero browser runtime and zero JavaScript dependency, because fixture checks run in the Rust compiler.

## Recursive Shape Algorithm Added

The fixture validator now walks object and array values recursively:

1. If expected type is `Option<T>`, validate present values as `T`; missing fields remain accepted.
2. If expected type is `Array<T>`, require an array literal and validate each item as `T`.
3. If expected type is an object schema, require an object literal and apply strict field validation.
4. If expected type is a scalar alias, validate the base type then apply attached checks.
5. Every error carries the nested path, including array indexes.

This mirrors the Zod-style recursive parse/check flow while staying Wex-native and compile-time for fixture data.

## Literal Domain Algorithm Added

Zod exposes `literal`, `enum`, and unions for closed value domains. Wex now provides the same MVP capability through scalar checks:

1. `@literal(...)` requires exactly one literal matching the resolved base type.
2. `@oneOf(...)` requires one or more literals, all matching the resolved base type.
3. Fixture validation compares the parsed fixture primitive to the literal domain after base type validation.
4. Mixed domains are rejected at schema-check time, not during code generation.

This keeps Wex's language core Rust-owned while still giving authors strict enum-like modeling.

## Runtime Boundary Contract Added

Zod's core parse path separates a schema definition, a payload, accumulated issues and parse/check execution. Wex keeps the useful architecture but moves ownership to Rust/Wasm instead of JavaScript:

1. The compiler builds the canonical Wex name graph.
2. The schema boundary planner assigns stable numeric schema IDs and check IDs.
3. Compile-time fixtures continue to validate in Rust and transfer nothing to the browser.
4. Future runtime validation must opt in explicitly and consume `wex.schema-boundary.v1`.
5. The browser host adapter can transport bytes or descriptors, but cannot define validation truth.

New command:

```bash
wexc inspect --emit schema-boundary input.wex
```

The output declares `runtime_owner: "rust_wasm"`, `js_validation_core: false`, `wasm_required_by_default: false`, and `activation: "explicit_runtime_boundary_only"`.

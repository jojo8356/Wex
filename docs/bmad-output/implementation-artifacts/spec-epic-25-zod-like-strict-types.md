# Epic 25 — Zod-Like Strict Type Schemas For Wex

Date: 2026-08-06

## Goal

Make Wex type declarations behave like first-class schemas: strict by default, validated at compile time where possible, and reusable by fixtures, component params, state, generated Rust runtime, and future editor tooling.

Wex must not depend on Zod or JavaScript. The algorithm borrows the useful shape from Zod:

- schema definitions are explicit data
- base type parsing happens before checks
- checks attach to schemas
- issues are structured and path-aware
- output type is trusted only after validation

## Research Inputs

- Zod GitHub core schemas: https://github.com/colinhacks/zod/blob/main/packages/zod/src/v4/core/schemas.ts
- Zod GitHub core checks: https://github.com/colinhacks/zod/blob/main/packages/zod/src/v4/core/checks.ts
- Zod GitHub parse: https://github.com/colinhacks/zod/blob/main/packages/zod/src/v4/core/parse.ts
- Zod GitHub errors: https://github.com/colinhacks/zod/blob/main/packages/zod/src/v4/core/errors.ts
- Zod Core docs: https://zod.dev/packages/core
- Zod v4 release notes: https://zod.dev/v4
- Zod JSON Schema docs: https://zod.dev/json-schema

## Architecture Decision

Wex will implement its own Rust-first schema/type checker:

- `TypeSchema`: canonical schema graph built from Wex type declarations.
- `TypeCheck`: attached constraints such as `pattern`, `min`, `max`, `minLength`, `maxLength`, `urlProtocol`, later custom Rust checks.
- `TypeIssue`: structured diagnostic issue with schema path and source span.
- `validate_fixture`: first consumer, because fixture data is compile-time known and easy to verify without runtime weight.

No JS runtime, no Zod dependency, no generated JS validation core. Runtime validation metadata is Rust/Wasm-owned through `wex.schema-boundary.v1`; compile-time-only schemas do not force Wasm or browser transfer.

`miette` stays deferred until Wex diagnostic JSON v1 and schema-boundary diagnostic paths/codes are stable.

## Stories

### 25-1 — Scalar Alias Type With Attached Checks

As a Wex author, I can declare a strict scalar alias:

```wex
type ProductId = String @pattern("prod_[0-9]+")
```

Acceptance:

- Parser accepts object types and scalar alias types.
- AST preserves base type and checks.
- Unknown check names fail with a Wex diagnostic.
- Invalid check target fails: `Int @pattern(...)` is rejected.
- Existing object type syntax keeps working.

### 25-2 — Fixture Validation Against Type Schemas

As a Wex author, fixture data is validated against the declared component param type.

Acceptance:

- Fixture field names must exist in the target object type.
- Fixture value primitive must match expected scalar type.
- Scalar aliases apply their checks transitively.
- Errors include path, expected type/check, received value kind, and source span.

### 25-3 — Strict Object Shape Policy

As a Wex author, object schemas are strict by default.

Acceptance:

- Extra fixture fields are rejected.
- Missing required fields are rejected.
- Optional fields use `Option<T>` and can be omitted.
- `Array<T>` validates each element once fixture arrays exist.

### 25-4 — Schema JSON Inspect Output

As tooling, I can inspect the canonical Wex schema graph.

Acceptance:

- `wexc inspect --emit schemas` outputs `wex.schemas.v1`.
- Output includes objects, scalar aliases, checks, and source spans.
- This output is machine-readable and stable for AI/LSP tooling.

### 25-5 — Runtime/Rust Codegen Schema Boundary

As the compiler backend, generated Rust receives already-validated schema metadata.

Acceptance:

- Wasm generation does not need JS validators.
- Runtime only receives compact schema IDs/check IDs when runtime validation is explicitly needed.
- Compile-time fixture validation adds zero browser loading cost.
- `wexc inspect --emit schema-boundary` exposes `wex.schema-boundary.v1`.

### 25-6 — Literal, Enum And Literal-Union Scalar Checks

As a Wex author, I can model exact values and small enum domains:

```wex
type Visibility = String @oneOf("public", "private")
type Featured = Bool @literal(true)
type Rank = Int @oneOf(1, 2, 3)
```

Acceptance:

- Parser accepts bool check arguments.
- `@literal(...)` validates exactly one expected literal.
- `@oneOf(...)` validates a literal set of the same scalar type.
- Mixed literal sets fail during schema validation.
- Fixture failures are path-aware and structured.

## First Implementation Slice

Implement 25-1 partially and 25-2 for object fixtures using existing primitive fixture values.

Rationale:

- High value now.
- Low runtime risk.
- Proves the schema/check model before expanding syntax.

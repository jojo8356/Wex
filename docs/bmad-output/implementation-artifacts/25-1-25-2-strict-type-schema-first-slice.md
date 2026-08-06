# Epic 25 First Slice — Strict Type Schemas

Status: done

Date: 2026-08-06

## Delivered

Wex now has the first Rust-owned, Zod-inspired strict type schema path:

```wex
type ProductId = String @pattern("prod_[0-9]+")
type Product = { id: ProductId name: String stock: Int active: Bool }

fixture ProductCard product {
  id: "prod_42"
  name: "Desk"
  stock: 3
  active: true
}
```

The compiler validates the fixture against the component param schema before any browser artifact is emitted. This has no JavaScript runtime and no browser loading cost.

## Compiler Changes

- Parser: scalar alias types and attached checks.
- AST/HIR/name graph: object schemas and alias schemas are represented explicitly.
- Checker: alias base type validation, check compatibility validation, regex compilation validation.
- Fixture validation: strict object fields, required fields, optional fields through `Option<T>`, primitive type compatibility, scalar alias checks.
- Diagnostics: structured Wex errors `WEX0601` through `WEX0605`.

## Tests

- `cargo test -p wex_compiler --test check`
- `cargo test --workspace`

Both passed on 2026-08-06.

## Follow-up Slice: 25-4 Schema Inspect

Delivered after the first slice:

- `wexc inspect --emit schemas <file.wex>`
- `wex.schemas.v1`
- source path, schema spans, object strictness, required flags, scalar aliases, checks and typed check args
- compiler and CLI tests proving JSON is machine-readable

## Follow-up Slice: Scalar Range And Length Checks

Delivered after schema inspect:

- `String @minLength(n)`
- `String @maxLength(n)`
- `Int @min(n)`
- `Int @max(n)`
- compatibility validation rejects string checks on `Int` and numeric checks on `String`
- fixture validation applies the checks at compile time with `WEX0605_FIXTURE_CHECK_FAILED`
- `wex.schemas.v1` carries the new checks as typed check arguments

## Follow-up Slice: 25-3 Recursive Object And Array Fixtures

Delivered after scalar checks:

- fixture object literal values: `{ width: 120 height: 80 }`
- fixture array literal values: `["desk", "office"]`
- arrays of object literals: `[{ id: "prod_1" }, { id: "prod_2" }]`
- recursive strict object validation
- `Array<T>` item validation using the same scalar alias/object rules
- nested diagnostic paths such as `product.dimensions.depth`, `product.dimensions.height`, and `product.tags[0]`

## Follow-up Slice: 25-6 Literal, Enum And Literal-Union Checks

Delivered after recursive fixtures:

- `String @literal("...")`
- `String @oneOf("public", "private")`
- `Int @literal(n)` / `Int @oneOf(1, 2, 3)`
- `Bool @literal(true)` / `Bool @oneOf(true, false)`
- parser support for bool check arguments
- schema validation rejects mixed literal sets
- fixture validation rejects values outside the declared literal domain

## Remaining Epic 25 Work

- 25-5: generate compact Rust/Wasm schema boundary metadata for runtime validation when explicitly required.

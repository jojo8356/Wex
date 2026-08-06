# 25-1 — Scalar Alias Type With Attached Checks

## Status

Done.

## User Value

Wex authors can create strict branded scalar types without JavaScript:

```wex
type ProductId = String @pattern("prod_[0-9]+")
type ProductName = String @minLength(3) @maxLength(80)
type Stock = Int @min(0) @max(99)
```

## Acceptance Criteria

- [x] Parser accepts scalar alias declarations.
- [x] Parser preserves attached checks in AST.
- [x] Checker validates scalar alias base type exists.
- [x] Checker validates check compatibility with base type.
- [x] Checker compiles `@pattern` regexes during alias validation.
- [x] Invalid check names produce a structured Wex diagnostic.
- [x] Existing object type declarations continue to parse and check.

## Implementation Notes

Use Rust-owned schema/check metadata. Do not add Zod or JS runtime validation.

Initial checks:

- `@pattern("...")` for `String` aliases.
- `@min(n)`, `@max(n)` for `Int`.
- `@minLength(n)`, `@maxLength(n)` for `String`.

## Implementation Notes

Delivered in the first Epic 25 implementation slice:

- `TypeDecl` can now be either an object schema or scalar alias schema.
- AST, HIR and name graph preserve alias base type plus attached checks.
- `WEX0601_INVALID_TYPE_CHECK` rejects unknown checks, incompatible checks, and invalid Rust regex syntax.
- `WEX0605_FIXTURE_CHECK_FAILED` rejects compile-time fixture values that violate pattern, range or length checks.
- Wex stays Rust-owned: no Zod dependency and no JavaScript validation runtime.

## Validation

- `cargo test -p wex_compiler --test check`
- `cargo test --workspace`
 

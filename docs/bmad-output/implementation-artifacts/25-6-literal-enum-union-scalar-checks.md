# 25-6 — Literal, Enum And Literal-Union Scalar Checks

## Status

Done.

## User Value

Wex authors can model Zod-like literals, enums and unions of literal values without JavaScript:

```wex
type Visibility = String @oneOf("public", "private")
type Featured = Bool @literal(true)
type Rank = Int @oneOf(1, 2, 3)
```

## Acceptance Criteria

- [x] Parser accepts bool check arguments.
- [x] `@literal(...)` accepts exactly one literal matching the scalar base type.
- [x] `@oneOf(...)` accepts one or more literals matching the scalar base type.
- [x] Mixed literal argument types are rejected with `WEX0601_INVALID_TYPE_CHECK`.
- [x] Fixture values that are outside the literal set fail with `WEX0605_FIXTURE_CHECK_FAILED`.
- [x] `wex.schemas.v1` preserves literal and oneOf checks with typed arguments.

## Implementation Notes

This is Wex's MVP equivalent of Zod `literal`, `enum`, and literal unions. It is implemented as Rust-owned schema checks:

- `String @literal("...")`
- `String @oneOf("a", "b")`
- `Int @literal(n)`
- `Int @oneOf(1, 2, 3)`
- `Bool @literal(true|false)`
- `Bool @oneOf(true, false)`

No Zod dependency and no JavaScript runtime validator are introduced.

## Validation

- `cargo test -p wex_compiler --test parser literal_and_one_of`
- `cargo test -p wex_compiler --test check`
- `cargo test -p wex_compiler --test schema`
- `cargo test --workspace`

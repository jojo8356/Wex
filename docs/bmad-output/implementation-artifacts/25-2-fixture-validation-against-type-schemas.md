# 25-2 — Fixture Validation Against Type Schemas

## Status

Done.

## User Value

Compile-time fixture data must satisfy the schema used by the component.

## Acceptance Criteria

- [x] Fixture target must map to a component param.
- [x] Fixture object fields must exist on the object type.
- [x] Required object fields must be present.
- [x] `Option<T>` fields may be omitted.
- [x] Primitive fixture values must match expected types.
- [x] Scalar aliases validate through their base type and attached checks.
- [x] Failures use structured Wex diagnostics.

## Implementation Notes

Use compile-time validation first. This adds no browser runtime or loading cost.

Delivered diagnostics:

- `WEX0602_FIXTURE_TYPE_MISMATCH`
- `WEX0603_FIXTURE_UNKNOWN_FIELD`
- `WEX0604_FIXTURE_MISSING_FIELD`
- `WEX0605_FIXTURE_CHECK_FAILED`

Current fixture syntax still supports flat primitive object fields only. Nested fixture objects and explicit fixture arrays remain future parser/schema work.

## Validation

- `cargo test -p wex_compiler --test check`
- `cargo test --workspace`

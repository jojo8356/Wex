# 25-3 — Strict Object Shape Policy

## Status

Done.

## User Value

Object schemas are strict by default, like a safe Zod object without passthrough.

## Acceptance Criteria

- [x] Extra fixture fields fail.
- [x] Missing required fields fail.
- [x] `Option<T>` fields are optional.
- [x] Object literal values validate recursively.
- [x] Array literal values validate each item against `Array<T>`.
- [x] Nested paths appear in structured diagnostics, e.g. `product.dimensions.height` and `product.tags[0]`.

## Implementation Notes

Keep strictness as the default. Any future `passthrough` mode must be explicit and visible in compiler reports.

Delivered syntax:

```wex
fixture ProductCard product {
  dimensions: { width: 120 height: 80 }
  tags: ["desk", "office"]
  related: [{ id: "prod_1" }, { id: "prod_2" }]
}
```

Implementation:

- AST and HIR now preserve recursive fixture values through `value_node`.
- Existing `value` strings remain for compatibility with flat fixture consumers.
- Checker validates nested object shape using the same strict object policy as top-level fixtures.
- Checker validates arrays by applying the inner type to every item.

## Validation

- `cargo test -p wex_compiler --test parser --test hir`
- `cargo test -p wex_compiler --test check`
- `cargo test --workspace`

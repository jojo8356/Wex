# 25-4 — Schema JSON Inspect Output

## Status

Done.

## User Value

AI agents, CI, and future editor tooling can inspect Wex schemas as stable JSON.

## Acceptance Criteria

- [x] `wexc inspect --emit schemas <file.wex>` emits `wex.schemas.v1`.
- [x] Output includes object schemas, scalar aliases, checks, spans, and source names.
- [x] JSON is stable and machine-readable.

## Implementation Notes

Use this as the future bridge to LSP diagnostics and documentation generation.

Implemented as a dedicated schema graph emitter, not as a filtered `name-graph` dump. This keeps schema tooling independent from component/local symbol inspection.

## Delivered Shape

```json
{
  "schema_version": "wex.schemas.v1",
  "source": "input.wex",
  "schemas": [
    {
      "name": "Product",
      "span": { "start": 0, "end": 42 },
      "kind": "object",
      "strict": true,
      "fields": [
        {
          "name": "id",
          "type_name": "ProductId",
          "required": true,
          "span": { "start": 17, "end": 30 }
        }
      ]
    }
  ]
}
```

Alias schemas include `base_type` and structured check arguments.

## Validation

- `cargo test -p wex_compiler --test schema`
- `cargo test -p wexc --test cli inspect_command_emits_schema_graph_json`
- `cargo test --workspace`

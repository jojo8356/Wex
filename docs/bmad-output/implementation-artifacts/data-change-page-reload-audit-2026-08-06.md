# Data Change Page Reload Audit

Date: 2026-08-06

## Question

When Wex data changes, does the page reload?

## Verdict

Runtime component data changes do not reload the page in the current Wex runtime path. They dispatch through Wasm/Rust and apply local DOM patches through the browser host boundary.

Changing source files, fixture literals, or build inputs is different: that is compile-time data. The browser cannot see those changes until the project is rebuilt and the browser document is refreshed by the user or future dev-server tooling.

## Runtime Path

Current interactive path:

1. DOM listener fires.
2. Host adapter ensures Wasm is ready.
3. Wasm handler runs.
4. Runtime returns a patch descriptor or uses a precompiled patch buffer.
5. Browser host adapter mutates only targeted DOM nodes.

Evidence:

- `RuntimeEngine::dispatch_with_host` calls `ensure_wasm_ready`, `dispatch_handler`, then `apply_patch_batch`.
- `RuntimeEngine::dispatch_keyed_list_patch_with_host` calls `apply_keyed_list_patch` after handler dispatch.
- `emit_browser_host_adapter_js` implements DOM mutations with `setAttribute`, `insertBefore`, `remove`, and `replaceWith`.
- No product runtime code path calls `location.reload`, `location.assign`, `history.pushState`, `document.write`, form submit, or full-document replacement.

## Data Kinds

| Data kind | Current behavior | Page reload? |
| --- | --- | --- |
| Static HTML/CSS from Wex source | Built into output artifacts | Yes, only after rebuild/manual browser refresh |
| Fixture data | Compile-time validated and emitted into generated artifacts | Yes, only after rebuild/manual browser refresh |
| Handler-triggered state/list data | Wasm/Rust runtime state plus DOM patch | No |
| Keyed list rows | Stable keyed diff and host DOM patch | No |
| Future remote data fetching | Not implemented yet | Unknown until story defines cache/update semantics |
| Future dev hot reload | Not implemented yet | Unknown; should be explicit tooling-only behavior |

## Confirmed No-Reload Mechanisms

- Patch plan strategy: `single_host_call_per_interaction`.
- Host binding: `dom.apply_patch_batch`.
- Keyed list strategy: `stable_keyed_dom_patch`.
- Wasm loading: `defer_until_interactive`.
- Runtime adapter: `core_js_required: false`.
- Browser host adapter: local DOM operations, no navigation API.

## Existing Test Coverage

Passed:

```bash
cargo test -p wex_runtime_wasm --test runtime_host
cargo test -p wex_compiler --test browser_host_adapter --test runtime_adapter --test patch_plan
cargo test --workspace
```

Coverage includes:

- host operation order: attach listener -> ensure Wasm -> dispatch handler -> apply patch;
- keyed list payload patching after handler execution;
- missing dispatch/keyed bindings fail before host mutation;
- host adapter executes keyed DOM operations;
- runtime adapter remains `core_js_required: false`;
- patch plans stay batched and inspectable.

## Gaps

- There is no explicit regression test named "does not reload page".
- The browser host adapter uses `template.innerHTML` to parse row HTML templates for keyed inserts/updates. This is not a page reload, but it is a local HTML parsing surface that should remain compiler-owned and sanitized.
- Future live data fetching is not implemented, so there is no cache invalidation or streaming update policy yet.
- Future dev-server hot reload should be marked tooling-only and must not be confused with production runtime data updates.

## Recommendations

1. Add a regression test that scans generated production host adapter output for forbidden navigation primitives:
   - `location.reload`
   - `location.assign`
   - `location.replace`
   - `history.pushState`
   - `history.replaceState`
   - `document.write`
   - `document.documentElement.innerHTML`
   - `document.body.innerHTML`
2. Add a browser-level test that records `performance.getEntriesByType("navigation").length` before/after a Wex interaction and asserts it does not increase.
3. When data fetching lands, define a dedicated story for:
   - source of truth: Rust/Wasm state store;
   - update trigger: event, stream, timer, or server signal;
   - patch shape: keyed diff or targeted scalar patch;
   - reload policy: forbidden by default.
4. Keep dev hot reload as a separate tooling feature, explicitly outside production runtime.

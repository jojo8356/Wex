# Runtime and Compatibility

## Core Runtime Policy

The Wex core language, standard compiler behavior, standard runtime, and primitive UI model must not depend on JavaScript. JavaScript can exist as an optional compilation target or extension runtime, but not as a required core layer.

## Compilation Targets

Feature targets:

- `native_html`
- `native_css`
- `wasm`
- `rust_runtime`
- `wasm+web_api_binding`
- `adapter`
- `optional_javascript`
- `rejected`

JavaScript policy:

- JavaScript output is optional.
- JavaScript output must declare `core_dependency false`.
- Community JavaScript extensions are outside core.
- Community JavaScript extensions must be declared, sandboxed, and visible in reports.
- Core MVP features cannot require `optional_javascript`.

Example:

```wex
compile target javascript {
  optional true
  core_dependency false
}

extension community.analytics {
  runtime javascript
  sandbox required
  core false
}
```

## Compatibility Report

The compiler must emit a compatibility report showing how each feature is implemented and whether any JavaScript dependency exists.

```wex
compatibility report {
  wasm: ["form.validation", "router.matching"]
  rust_runtime: ["dom.diff", "scheduler", "resource_cache"]
  web_api_binding: ["dom.events", "focus.management"]
  native_html: ["static.markup"]
  native_css: ["css.container_queries"]
  optional_targets: ["javascript"]
  community_extensions_js: ["community.analytics"]
  js_dependency: []
  js_dependency_bytes: 0
}
```

## Browser Baseline

MVP baseline:

- Chrome >=120;
- Edge >=120;
- Firefox >=120;
- Safari >=17;
- iOS Safari >=17;
- Chrome Android >=120.

## Capability Tables

Compatibility tables are maintained in two forms:

- generated JSON artifacts for inspection, tooling, reports, and docs;
- Rust static maps for fast compiler validation.

Required tables:

- `html_capabilities.v1`;
- `css_capabilities.v1`;
- `web_api_bindings.v1`;
- `tailwind_adapter.v1`;
- `browser_baseline.v1`.

Keyed list DOM patching uses the declared host binding `dom.apply_keyed_list_patch`; it is part of `web_api_bindings.v1`, not a hidden JavaScript framework behavior.

## Feature Fallback

Each feature declares one implementation strategy:

- `native_html`;
- `native_css`;
- `wasm`;
- `rust_runtime`;
- `wasm+web_api_binding`;
- `adapter`;
- `optional_javascript`;
- `rejected`.

MVP rule: a core feature cannot select `optional_javascript` as its required strategy.

## DOM and Memory

Wex treats DOM as a controlled external resource.

Requirements:

- typed DOM handles;
- component-owned signals, effects, and DOM refs;
- cleanup on unmount;
- no DOM refs escaping component lifetime;
- no forgotten timers, listeners, or effects;
- minimal Web API bindings when the browser requires them.

Example DOM ref:

```wex
client component SearchBox {
  dom inputRef: HtmlInputElement

  view {
    input(
      ref: inputRef,
      type: "search",
      value: query,
      onInput: query = event.value
    )
  }
}
```

Example lifecycle cleanup:

```wex
client component Clock {
  signal now: Date = Date.now()

  effect uses timer {
    let interval = timer.every(1000, () => {
      now = Date.now()
    })

    cleanup {
      interval.cancel()
    }
  }
}
```

Memory policy:

```wex
memory policy {
  component owns signals, effects, dom refs
  unmount releases effects, listeners, timers, refs
  dom refs cannot escape component lifetime
  web_api_binding values must be borrowed or explicitly retained
}
```

# Wex Official Benchmarks

This suite is the reproducible benchmark surface used to evaluate the claim that Wex can ship faster, lighter pages than JavaScript-heavy app stacks.

Run:

```bash
npm run benchmark:official
```

Quick fixture generation without browser metrics:

```bash
node benchmarks/official/run-official-benchmarks.mjs --generate-only
```

Measured scenarios:

- `counter`: minimal interactivity and Wasm boot cost.
- `input-counter`: minimal `onInput` interactivity and Wasm boot cost.
- `form-validation`: input validation and accessible error patching.
- `filtered-list-1000`: list filtering over 1000 rows.
- `todo-keyed`: keyed inserts, toggles and deletes.
- `cart`: e-commerce quantity and total updates.
- `framework-page`: Astro-like static HTML, React hydrated shell and Svelte-style compiled shell.

Current Wex coverage is intentionally explicit. Wex variants are generated only when the language can express the scenario without falling back to handwritten application JavaScript. Blocked scenarios stay in the suite so the compiler roadmap and performance claim remain honest.

Output:

- generated pages: `benchmarks/official/.generated/`
- metrics JSON: `benchmarks/official/.generated/official-benchmark-results.json`

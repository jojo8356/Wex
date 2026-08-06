# Language Contract

## Core Identity

Wex is a frontend programming language for building faster and lighter web pages with static verification. It is intended for human authors and AI agents, so its syntax must be low-ambiguity, deterministic after formatting, and resistant to silent failure.

## Type System

- No `any` default.
- No `undefined`-style implicit absence.
- No unsafe implicit coercions.
- `Option<T>` is the standard absence model.
- `Result<T, E>` is the standard recoverable error model.
- Tagged unions and pattern matching are native.
- Unsafe escape hatches must be explicit and searchable.

## Effects

Functions declare effects in signatures or equivalent compiler-visible metadata.

Required initial effect names:

- `pure`
- `network`
- `dom`
- `storage`
- `timer`
- `random`
- `secret`
- `database`

The compiler must reject undeclared effect use. Client code must not use `secret` or `database`.

## Runtime Zones

Wex distinguishes runtime zones at language level:

- `client`
- `server`
- `shared`

`server` code can use server-only effects. `client` code cannot import or execute secret/database-capable code. `shared` code must remain valid in both target environments.

## Diagnostics

Compiler diagnostics must be useful to humans and agents. Each diagnostic should include:

- stable error code;
- human-readable message;
- source location;
- violated contract;
- likely cause;
- correction hint;
- machine-readable payload.

## Performance Contract

Performance is part of the language contract. Wex must support route-level budgets for:

- initial transfer;
- Wasm size;
- CSS size;
- hydration mode;
- JavaScript dependency size;
- interactive code per route;
- assets.

Example:

```wex
performance budget {
  route "/products/:slug" {
    max_initial_transfer: 45kb
    max_wasm: 30kb
    max_css: 8kb
    hydration: none
    js_dependency: 0kb
  }
}
```

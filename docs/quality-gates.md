# Wex Quality Gates

## Research Basis

Wex uses the Rust toolchain as the first quality layer:

- `cargo fmt --all -- --check` for stable formatting.
- `cargo clippy --workspace --all-targets -- -D warnings` for compiler-grade linting.
- rustfmt import and module reordering for deterministic alphabetical import blocks.
- Cargo workspace lint inheritance so every crate uses the same baseline.
- `rustdoc` warnings for crate-level docs and denied broken intra-doc links.

Reference points:

- Cargo supports manifest-level lint configuration through `[lints]` and workspace inheritance.
- Clippy supports `clippy.toml` for lint-specific thresholds.
- rustfmt supports project-level `rustfmt.toml`.
- rustdoc exposes documentation lints such as missing docs and broken intra-doc links.

## Wex-Specific Rules

Some product rules are not native Rust lints, especially because Wex emits browser-facing artifacts:

- checked-in JS/TS/HTML ternary conditions are forbidden;
- generated JS ternaries are tracked as debt and cannot increase;
- magic number debt is tracked and cannot increase;
- missing public Rust item documentation is tracked and cannot increase;
- missing comments on Rust functions, impls, structs, enums, traits, type aliases, constants,
  and statics are tracked and cannot increase;
- work comments must include a Wex issue id and a reason.

The command is:

```sh
cargo run -q -p wexc -- quality-lint --root . --rust-comments ratchet
```

Rust comment enforcement modes:

- `--rust-comments off`: do not check missing comments on Rust items.
- `--rust-comments ratchet`: default project mode; existing debt may remain, but cannot increase.
- `--rust-comments strict`: every Rust function, impl, struct, enum, trait, type alias, constant,
  and static must have an adjacent comment.

Current ratchet baselines:

- generated JS ternary debt: `0`
- Rust magic number debt: `45`
- missing public Rust documentation debt: `106`
- missing Rust item comment debt: `16`

When a cleanup removes debt, lower the matching constant in
`crates/wexc/src/quality_lint.rs` in the same change. This prevents quality from drifting
backward while keeping the current codebase shippable.

## Full Local Check

Run:

```sh
scripts/quality.sh
```

It executes:

1. `cargo fmt --all -- --check`
2. `cargo clippy --workspace --all-targets -- -D warnings`
3. `cargo test --workspace`
4. `cargo run -q -p wexc -- quality-lint --root . --rust-comments ratchet`

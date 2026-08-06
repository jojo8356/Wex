# Story 20-3: Canonical URL and Duplicate Route Policy Gates

Status: done
Date: 2026-08-06

## Implementation

- `wexc build` now accepts `--site <absolute-url>`.
- `--site https://example.com/` normalizes to `https://example.com`.
- If a component has no explicit `seo canonical`, Wex derives `https://example.com/<ComponentName>`.
- If a component declares `seo canonical`, it wins over `--site`.
- Build now rejects SEO canonical URLs that are not absolute HTTP(S) URLs.
- Build now rejects canonical URLs with fragments because Google does not support canonical URL fragments.
- The existing no-default-domain policy remains: no `--site` and no explicit canonical means no sitemap `<loc>`.

## Files

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `_bmad-output/implementation-artifacts/spec-20-3-canonical-url-and-duplicate-route-policy-gates.md`
- `_bmad-output/implementation-artifacts/sprint-status.yaml`

## Verification

- `cargo fmt`
- `cargo test -p wexc --test cli build_command_site_derives_canonical_for_page_without_explicit_canonical`
- `cargo test -p wexc --test cli build_command_rejects_relative_canonical`
- `cargo test -p wexc --test cli build_command_rejects_fragment_canonical`
- `cargo run -p wexc -- build --out _bmad-output/benchmark-runs/seo-canonical-social-evidence-2026-08-06/dist --site https://example.com fixtures/ProductList.wex`
- `cargo run -p wexc -- verify --strict _bmad-output/benchmark-runs/seo-canonical-social-evidence-2026-08-06/dist`
- `cargo test`

All verification commands passed.

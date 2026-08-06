# Story 21-1: Project SEO Config File

Status: done
Date: 2026-08-06

Implemented `wexc build-project --config <wex-project.json> --out <dir>` with project-level `site` and route declarations.

Files:

- `crates/wexc/src/main.rs`
- `crates/wexc/tests/cli.rs`
- `fixtures/wex-project.json`

Verification passed:

- `cargo test -p wexc --test cli build_project_config_writes_multiple_complete_route_pages`

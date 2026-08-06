---
title: '22-5 Route Discovery Tests and Fixture Project'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-22-file-system-routing.md'
---

# Story 22-5: Route Discovery Tests and Fixture Project

## Intent

Wex needs durable examples proving the file-system routing contract.

## Acceptance Criteria

1. Given the fixture file-route project, when `build-project` runs, then it emits `/`, `/about`, and `/products/card`.
2. Given route groups and index files, when reports are inspected, then the output paths are deterministic.
3. Given the test suite, when route discovery changes regress, then tests fail.

## Implementation

- Added `fixtures/wex-file-routes-project.json`.
- Added `fixtures/routes/index.wex`.
- Added `fixtures/routes/products/card.wex`.
- Added `fixtures/routes/(marketing)/about.wex`.
- Added CLI regression tests for successful discovery and dynamic route rejection.

## Verification

- `cargo test -p wexc --test cli build_project_file_system_routing` -- passed.

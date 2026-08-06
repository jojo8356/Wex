---
title: '23-3 Strict Local Store and Dependency Projection'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-23-wex-package-manager.md'
---

# Story 23-3: Strict Local Store and Dependency Projection

## Intent

Wex should inherit pnpm's strictness principle: only declared direct dependencies should be visible to a project.

## Acceptance Criteria

1. Given a locked package, when install runs, then a package entry exists under `.wex/store/<name>@<version>/`.
2. Given a direct dependency, when install runs, then a projection exists under `.wex/deps/<name>.json`.
3. Given indirect or undeclared packages, when not in the manifest, then no projection is created for them.

## Implementation

- Added `.wex/store` package entries.
- Added `.wex/deps` direct dependency projections.
- Locking is sorted deterministically by package name.

## Verification

- `cargo test -p wexc --test cli package_add_install_writes_lockfile_store_and_strict_dependency_projection` -- passed.

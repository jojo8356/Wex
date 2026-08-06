---
title: '23-2 Add Dependency and Lockfile Install'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-23-wex-package-manager.md'
---

# Story 23-2: Add Dependency and Lockfile Install

## Intent

Wex users should be able to declare packages and produce a deterministic lockfile.

## Acceptance Criteria

1. Given a package manifest, when `wexc add ui-kit@1.2.3` runs, then `dependencies.ui-kit` is updated.
2. Given `--dev`, when `wexc add --dev test-kit@0.1.0` runs, then `devDependencies.test-kit` is updated.
3. Given installed dependencies, when the lockfile is inspected, then package source and integrity are recorded.

## Implementation

- Added `wexc add [--dev] <package>@<version>`.
- Added `wexc install`.
- Added `wex.lock.json` generation.

## Verification

- `cargo test -p wexc --test cli package_add_install_writes_lockfile_store_and_strict_dependency_projection` -- passed.

---
title: '23-4 Custom Project Scripts and Direct Aliases'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-23-wex-package-manager.md'
---

# Story 23-4: Custom Project Scripts and Direct Aliases

## Intent

Wex projects need ergonomic custom commands for build, test, lint and app-specific workflows.

## Acceptance Criteria

1. Given `scripts.echo-arg`, when `wexc run echo-arg -- value` runs, then the script receives `value`.
2. Given a custom script that does not conflict with built-ins, when `wexc <script>` runs, then Wex executes the script.
3. Given no script name, when `wexc run` runs, then available scripts are listed.
4. Given a built-in command name, when invoked, then built-in commands keep priority.

## Implementation

- Added `wexc run <script> [-- args...]`.
- Added `wexc run` script listing.
- Added direct script alias fallback after built-in command dispatch.
- Added script environment variables `WEX_PACKAGE_NAME` and `WEX_PACKAGE_VERSION`.

## Verification

- `cargo test -p wexc --test cli package_run_executes_custom_script_with_args_and_direct_alias` -- passed.

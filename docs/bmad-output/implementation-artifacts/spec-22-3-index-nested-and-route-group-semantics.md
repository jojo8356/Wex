---
title: '22-3 Index, Nested and Route Group Semantics'
status: 'done'
date: '2026-08-06'
parent:
  - '_bmad-output/implementation-artifacts/spec-epic-22-file-system-routing.md'
---

# Story 22-3: Index, Nested and Route Group Semantics

## Intent

Wex route naming should stay familiar to users coming from React Router, Next.js and SolidStart.

## Acceptance Criteria

1. Given `index.wex` or `_index.wex`, when discovered, then it maps to the parent URL.
2. Given nested folders, when discovered, then each folder becomes a URL segment.
3. Given a parenthesized folder such as `(marketing)`, when discovered, then it does not add a URL segment.
4. Given a dot in a file stem, when discovered, then Wex can map it to nested URL segments for React Router-style compatibility.
5. Given `convention: "next"` and `page.wex`, when discovered, then the file maps to the parent folder route.

## Implementation

- Added configurable index names.
- Added configurable leaf names, with `page` as the Next convention default.
- Added route group folder stripping.
- Added dot-delimiter splitting for static file stems.

## Verification

- `cargo test -p wexc --test cli build_project_file_system_routing_discovers_nested_index_and_groups` -- passed.

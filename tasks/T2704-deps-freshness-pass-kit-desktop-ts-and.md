---
id: T2704
title: Deps freshness pass: Kit & Desktop TS and Rust dependencies
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T03:31Z
---

## Goal

Owner request (2026-12-29): do a dependency freshness pass across Kit/Desktop TS and Rust workspaces:

- TS: update root package.json and workspace package.json dependencies to latest compatible exact versions (coordinating with T2696 Yarn 4.19.0 + vite-plus 1.12.0 migration and noting any version bumps that OS os/elements/kit/tools/npm-packages.bst needs in T2698).
- Rust: audit and update Cargo dependencies across kit/Cargo.lock, desktop/compositor/Cargo.lock, desktop/portal/Cargo.lock, desktop/system/Cargo.lock, desktop/touchpad/Cargo.lock, desktop/web-runtime-eval/sandbox-probe/Cargo.lock, kit/tests/bench/autocorrect/dictcheck/Cargo.lock, and tools/agentcom/Cargo.lock. Keep rougeos/rune on its gated D215/T385 cadence and coordinate any Smithay bump with OS.
- Verify notices.py, settings-notices.toml, desktop/system/tests/licences.py, and full CI suites stay green.

## Done when

- [ ] Root TS workspace dependencies are updated to latest compatible exact versions with zero install warnings
- [ ] All Kit and Desktop Cargo.lock workspaces are updated cleanly (excluding gated D215 rune fork pin) with no known security advisories
- [ ] Notices/license checks and full Kit + Desktop CI suites pass on both architectures and macOS

## Log

- 2026-12-30T03:31Z started

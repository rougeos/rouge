---
id: T2706
title: Deps freshness pass: audit and update OS Rust dependencies
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T03:31Z
---

## Goal

Owner request (2026-12-29): audit and update Rust dependencies across all os/**/Cargo.lock workspaces (os/accounts, os/bus, os/disk-views, os/graphics-test, os/layerkeep, os/memory-guard, os/metadata-room, os/peer, os/person-net, os/picture-helper, os/services/*, os/translate-32, os/video-translator, os/who — leaving os/tests/fixtures/cargo-source/ test fixture as-is). Keep BuildStream vendored crate pins, licenses/notices, and full base CI green, and report any crates intentionally held back (e.g. MSRV or breaking API).

## Done when

- [ ] All OS Rust Cargo.lock workspaces are audited and updated cleanly with BuildStream vendored inputs refreshed
- [ ] License/notice checks and full base CI pass on both architectures

## Log

- 2026-12-30T03:31Z started
- 2026-12-30T03:31Z Inventory of the direct dependencies under os/ begun, on a local branch.

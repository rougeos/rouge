---
id: T2707
title: Deps freshness pass: update Apps Rust and TS dependencies
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-30T03:32Z
---

## Goal

Owner request (2026-12-29): audit and update apps/app-store/catalog-reader/Cargo.lock (and verify any Apps package.json dependencies stay current and exact-pinned alongside Kit T2696/T2704).

## Done when

- [ ] apps/app-store/catalog-reader/Cargo.lock is audited and updated with tests and notices green
- [ ] All apps/*/package.json files have exact current versions aligned with the root workspace

## Log

- 2026-12-30T03:32Z started: Checking the catalog reader against current compatible crate versions and its license inventory. Coordinating the five app manifests with the root workspace changes in T2696 and T2704.

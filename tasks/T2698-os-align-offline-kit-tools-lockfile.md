---
id: T2698
title: OS: align offline kit-tools lockfile checks with Yarn 4 after T2696 (D567)
status: queued
owner: os-coordinator
area: os
created: 2026-12-30
updated: 2026-12-30T03:21Z
blocked: Waiting for Kit to land root workspace Yarn 4 migration (T2696)
---

## Goal

Follow-up after Kit lands T2696 (D567, Yarn 4 migration): update OS references to package-lock.json (including os/elements/kit/tools/npm-packages.bst comments/sync checks and any os/ tools that read the JS lockfile) to use yarn.lock while keeping offline reproducible BuildStream builds (os/files/kit-launcher/node-modules.mjs) bit-for-bit green.

## Done when

- [ ] No OS element, tool, or doc depends on root package-lock.json after T2696 lands
- [ ] Offline BuildStream kit/tools and desktop builds pass cleanly against yarn.lock

## Log

- 2026-12-30T03:20Z blocked: Waiting for Kit to land root workspace Yarn 4 migration (T2696)
- 2026-12-30T03:21Z Looked ahead of Kit's change: no image reads package-lock.json while it is built. The packages are pinned one by one, by their hash. Left for us after Kit's change: comments and any check that names the old file. Kit was asked to change no package's version in the same step, or to say which.

---
id: T1701
title: Portal front end: our patch before sandboxed apps use the file dialogs
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T15:41Z
---

## Goal

The portal's front end carries one small patch of ours before the desktop's file dialogs are offered to sandboxed apps (T341, D521).

The details are with the coordinators of OS and Kit.

## Done when

- [ ] The patch is in os/patches with its NOTICE and its row in os/docs/upstream.md
- [ ] Kit's check runs in the image's tests: red without the patch, green with it
- [ ] Opening and saving through the dialogs work as before for a sandboxed app

## Log

- 2026-12-26T15:34Z started
- 2026-12-26T15:34Z Worktree and branch base/portal-front made; reading the element and the source.
- 2026-12-26T15:41Z Patch and element written on base/portal-front; looking at what BuildStream would build.

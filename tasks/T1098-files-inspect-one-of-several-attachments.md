---
id: T1098
title: Files — Inspect one of several attachments without deselecting the rest
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:07Z
parent: T659
---

## Goal

T1095 found that using selection to preview one picture removes the others from the attachment list. Give Quick Look a temporary target within the active selection without writing to the chooser. Keep the design and keys for T659.

Use the shared picture reader. No new cache, permission, on-disk preference or automatic attachment.

## Done when

- [ ] Compare two selected files without changing their order, identities or eventual confirmation. Check a late decode, sorting, filtering, a new listing, other requests sharing the same folder and explicit dismissal. Keep normal single-file behavior and Save intact.
- [ ] Retire the preview when it loses its target. Never let a stale request or listing select a file or submit a choice. Show the failing control, check types and structure and review the nonvisual integration.
- [ ] Verify the signed change with Kit on both Linux architectures before landing. Leave visible controls and interaction with the desktop in T659.

## Log

- 2026-12-23T23:06Z started
- 2026-12-23T23:07Z Replaying the missing temporary target on T1092 and preserving T1095’s real picture checks. Testing two requests sharing the same snapshot, refresh, sorting and single selection separately.

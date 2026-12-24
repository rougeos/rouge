---
id: T1322
title: Files — Name a browser from its first frame for desktop restore
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:49Z
parent: T118
---

## Goal

The accepted T426 design ignores a window ID supplied after the first frame. Files on main gives a visible window its ID after a folder check. Carry the T1229 finding through the current launcher, preserving the T1214 answer to each Open.

A new window may reserve an opaque key, but only a successful visit creates a saved row. Reopening uses the original key. Leave the future restore launch protocol and temporary windows with their own tasks.

## Done when

- [ ] On the actual Files and Kit launch path, show the failure before the change and the same ID from the first frame after it. Check visible and windowless starts, an early Open, a refused visit, close and reopen, an early resize and old callbacks. No stray rows or recycled IDs.
- [ ] Compare the public behavior with T426 step 2, review and verify the change on both Linux targets and main. Keep the desktop restart trial separate.

## Log

- 2026-12-24T07:49Z started

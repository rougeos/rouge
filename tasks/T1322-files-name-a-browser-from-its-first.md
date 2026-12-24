---
id: T1322
title: Files — Name a browser from its first frame for desktop restore
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:54Z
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
- 2026-12-24T07:51Z Kit confirmed that the new desktop launch files in T1315 are independent of the browser ID. No competing change to Files. Use the original request order.
- 2026-12-24T07:51Z The current launcher takes a restored key only on first Activate. A first Open creates a separate row. Checking the initial frame and both requests with a recording Kit host and generated folders.
- 2026-12-24T07:53Z The current branch reproduced 11 changed-ID warnings across 10 cases using Kit’s step 2 React changes in a private archive. Visible Activate and early Open both started unnamed. A windowless start already had the correct ID when it first showed a browser.
- 2026-12-24T07:54Z The added launch assertions failed in all five visible-start cases against the old Files code. Both windowless controls passed. The first correction passed the scoped TypeScript and structure checks and 129 Mac tests with 21 skips. Checking the recorded first commits against both Kit versions.

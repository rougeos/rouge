---
id: T1329
title: Files — Keep an obsolete callback from dismissing a newer app removal question
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:04Z
parent: T1265
---

## Goal

T1327 found a callback from the previous list could close a new question about a different app after the new list was drawn. The same action before the new render must still close the old question immediately, as T1265 requires.

Bind the selection handler to the list the person can act on. Preserve cancellation of the earlier read while its list is still on screen. No change to the removal policy or the launcher.

## Done when

- [ ] Reproduce the delayed callback and protect the new question and in-flight inventory in a regression test. Retain the pre-render refusal, legitimate current deselection and stale binding checks. Exercise both sides of the render, including a missing row and unmount.
- [ ] Check the controller, types and related cases with generated replies. Verify the patch on the combined branches and both Linux targets. Keep actual removal and erasure off.

## Log

- 2026-12-24T08:04Z started
- 2026-12-24T08:04Z T1265 deliberately retires an old question while the old list is still in view. In T1327 a callback from that list could also retire the next list’s question after the new render. Work on kit/t1329-removal-list after T1302.

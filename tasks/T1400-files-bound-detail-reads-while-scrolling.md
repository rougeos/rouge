---
id: T1400
title: Files — Bound detail reads while scrolling past a slow folder
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:43Z
parent: T1391
---

## Goal

The T1399 trial held twelve file replies while the person scrolled through twelve disjoint groups. Each group kept a separate folder handle. All closed when the replies arrived, but the amount of work still running depended on the number of scrolls.

Keep outstanding work bounded while switching rows in one folder. A new group should get its details after an earlier group leaves. A closed window needs no more reads.

## Done when

- [ ] Repeat the held-response trial through rapid scroll, return, a changed listing, no remaining readers and a second window. Check the maximum number of active reads and handles, delivery of the current result and no publication after departure.
- [ ] Review the change against T1391. Verify that first names wait for no extra reads, run both Linux targets and compare with main.

## Log

- 2026-12-24T10:41Z started
- 2026-12-24T10:42Z Added a generated case that replaces all visible readers while the first lookup remains held. The old code opened 24 handles cumulatively by the time it should still have opened only one.
  - The in-flight flag now stays with the cached folder, and a retired batch skips reopening its parent for validation when it has no recipient. The current group starts after the earlier pin closes.
- 2026-12-24T10:43Z Reviewed the flag on the folder, final check with no readers and held response control. Signed 4884316f4 after 1616839f8. The combined Linux arm64 run passed strict types and 694 checks. One platform skip. All eight new checks passed in three further repeats.

---
id: T1411
title: Files — Keep a completed copy visible if its destination folder moved
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:01Z
parent: T797
---

## Goal

T1295 showed a copy completing under a different folder name. T1405 and T1409 covered a move whose target went to Trash. A regular Copy can wait much longer than a move. Check that the person can tell where the result needs attention.

Keep the original in place. A published copy remains complete with the same number of bytes. Check the original destination folder again, using the same evidence as T1409 where it applies. This does not verify the contents or name of a new file.

## Done when

- [ ] Compare an ordinary copy with the destination moving or being replaced, a failed final read, a shared copy, a late Stop and Keep Both. Keep other transfers and speeds independent. Verify that no retry can overwrite a competing item or publish a second copy.
- [ ] If the current result can hide a changed destination, prepare a focused nonvisual fix and a regression case. Preserve the current copy totals and no-op cases. Check the combined Linux results and compare main before landing.

## Log

- 2026-12-24T11:01Z started

---
id: T1532
title: Files: a navigation test presses a folder before the list is there
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-25
updated: 2026-12-25T07:39Z
---

## Goal

The test "only the matching row Open may follow its own selection before the next render" (`apps/files/test/navigation.test.mjs`) failed once on 2026-12-25, on the owner's Mac under load: the path was still empty where "Work" was expected.

The product is right. `useNavigation`'s `openFolder` does nothing while no list is shown, and nobody can press a row that is not there.

The test's `fixture` ends once the window is open, and does not wait until the browser has its `snapshot`. When the folder is read a little later than usual, the press is ignored.

A second reason to repair it: the lines before the failing one expect that a press is refused, so they also pass when there is no list at all.

It is rare. The same test passed 8 times alone, and its whole file 18 times, six at a time.

## Done when

- [ ] The fixture waits, with a bound, until the browser has the folder's list, before a test uses it
- [ ] Shown first with a folder read that is made to come late: the old fixture fails, the new one passes

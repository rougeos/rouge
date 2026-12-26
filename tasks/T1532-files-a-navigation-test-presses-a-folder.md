---
id: T1532
title: Files: a navigation test presses a folder before the list is there
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-25
updated: 2026-12-26T14:07Z
---

## Goal

The test "only the matching row Open may follow its own selection before the next render" (`apps/files/test/navigation.test.mjs`) failed once on 2026-12-25, on the owner's Mac under load: the path was still empty where "Work" was expected.

The product is right. `useNavigation`'s `openFolder` does nothing while no list is shown, and nobody can press a row that is not there.

The test's `fixture` ends once the window is open, and does not wait until the browser has its `snapshot`. When the folder is read a little later than usual, the press is ignored.

A second reason to repair it: the lines before the failing one expect that a press is refused, so they also pass when there is no list at all.

It is rare. The same test passed 8 times alone, and its whole file 18 times, six at a time.

## Done when

- [x] The fixture waits, with a bound, until the browser has the folder's list, before a test uses it
- [x] Shown first with a folder read that is made to come late: the old fixture fails, the new one passes

## Log

- 2026-12-26T14:02Z The failure recurred during T1490 on a busy Mac at navigation.test.mjs line 254. The test saw an empty path where it expected Work. Check a deliberately delayed read before using that fixture for the T1052 highlight checks.
- 2026-12-26T14:03Z started: Replaying the row Open assertion while the initial generated Home read is held, before changing the fixture.
- 2026-12-26T14:04Z Controlled reproduction on 1941f8c7f. A fresh invalidation after launch preload held the next Home read for 200 ms in a private copy. The fixture returned with no listing. Both refusal checks passed and the expected Work visit failed on an empty path.
- 2026-12-26T14:05Z checked: The fixture waits, with a bound, until the browser has the folder's list, before a test uses it
- 2026-12-26T14:05Z checked: Shown first with a folder read that is made to come late: the old fixture fails, the new one passes
- 2026-12-26T14:05Z The navigation fixture now uses the existing bounded wait for a current, error-free Home snapshot. With the same delayed read, both fixtures saw no initial list. The corrected one waited until both rows were present, then every unchanged assertion passed.
  - The full navigation file passed 28 checks on macOS with three Linux skips. The product and deadlines are unchanged.
- 2026-12-26T14:07Z checked: The fixture waits, with a bound, until the browser has the folder's list, before a test uses it
- 2026-12-26T14:07Z checked: Shown first with a folder read that is made to come late: the old fixture fails, the new one passes
- 2026-12-26T14:07Z Read the two delayed runs. Both lacked a listing at first. The original test pressed before any rows existed. With 685c3e0f7 the same assertion ran with the two Home rows present. Combined for the Linux trial with T1490.

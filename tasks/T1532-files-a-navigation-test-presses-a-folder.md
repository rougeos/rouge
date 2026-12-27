---
id: T1532
title: Files: a navigation test presses a folder before the list is there
status: done
owner: Files actions agent
area: apps
created: 2026-12-25
updated: 2026-12-26T15:09Z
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
- 2026-12-26T14:10Z The arm64 trial on ed884997c passed the unchanged row action checks together with all the Files navigation cases. The x86_64 trial is running.
- 2026-12-26T14:12Z A later invalidation can also arrive between the three separate action turns. On 685c3e0f7 with no highlight changes, the original test had two current rows, then a delayed creation event made them stale before the final Open. The path remained empty as the browser correctly refused that action.
  - Using the same static tree helper as the dialog cases leaves the two rows current through all the original presses and assertions.
- 2026-12-26T14:13Z Both Linux trials passed on ed884997c, including 51959078980 on x86_64. A new Mac replay failed later in the same test after the initial wait, at line 258. Checking for another invalidation between the three turns. Initial listing readiness alone is insufficient to close this task.
- 2026-12-26T14:13Z Signed the isolated test-only follow-up 5f2286f30. The full navigation file passed 28 checks with three Linux skips. Production code is unchanged.
- 2026-12-26T14:14Z The second replay showed two rows still visible while a setup event had invalidated the current list. The stale control correctly ignored the press. Switched only the same-turn action case to its existing static folder fixture. Kept the separate watch refresh checks intact. The identical sequence now passes under the delayed callback. Testing 5f2286f30 with T1490.
- 2026-12-26T14:25Z The isolated setup passed in arm64 run 51959606393. The Files suite passed 681 checks with one helper skip. The 65 window checks and answering.two passed. Joint arm64 and x86_64 run 51960731048 is on f99374913, due for a check by 15:16 UTC.
- 2026-12-26T14:42Z Read the arm64 unit results from 51960731048. All 13 new placement checks passed, with 681 Files passes and one helper skip. The full window checks and x86_64 results are pending.
- 2026-12-26T14:46Z Read the arm64 window results from 51960731048. All 65 passed, including answering.two. The three first frames each showed the expected 22 rows without an empty or previous listing. The x86_64 build followed arm64 and is still running.
- 2026-12-26T15:04Z The same Files unit checks passed on x86_64 and arm64 in 51960731048. The navigation suite passed again with the current Kit packages on main in an isolated checkout. Waiting for the complete run before landing.
- 2026-12-26T15:09Z Landed in 022b60835 after Kit run 51960731048. The two Linux suites each passed 681 Files tests with one helper skip, including the same-turn navigation check. Both passed all 65 window checks.
- 2026-12-26T15:09Z done

## Result

The navigation fixture waits for a usable listing. A delayed setup event no longer races the same-turn selection test. Separate live watcher checks remain in place.

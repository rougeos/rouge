---
id: T2154
title: Accounts — Read the current account again before a Files edit
status: done
owner: apps-store-writer
area: kit
created: 2026-12-27
updated: 2026-12-27T20:51Z
parent: T2144
---

## Goal

In T2152, Settings turned editing off and received success. A separate Files process still saw on and sent a simulated change while waiting for its watch. The account service publishes the replacement list before it replies.

Give Files a public way through Kit System to read that list again after preparation, immediately before each app data change. Keep current(list) as the watch’s cached value. Reuse Kit’s parsing and share the result with the open windows. No OS interface change.

## Done when

- [x] Read after the request even if an earlier read is in flight. Return a checked reading or an explicit unavailable outcome. A timeout, lost watch, absent or malformed file must never return the old on value as fresh.
- [x] Show the timing case with two independent readers and a delayed notification. Check unchanged, off and rapid off then on, including the revision. Document how Files can use the call and its limit if the account changes after the read.

## Log

- 2026-12-27T18:03Z assigned: apps-store-writer
- 2026-12-27T18:03Z The call, as agreed for the forty-fourth with T2144:
  - It begins a reading of its own after it was asked, also while another is under way, and answers either the checked list or a word for "not known".
  - A timeout, a lost watch, an absent, malformed or other-version file and a missing row are all "not known", and Files sends nothing.
  - The reading also goes to the watch, unless the watch has a newer one. `current(list)` stays the watch's last value.
- 2026-12-27T18:05Z started
- 2026-12-27T18:06Z The current account reread waits behind an earlier read and resolves without a value even on timeout. I will keep it for service replies and add accounts.read() for a separate checked reading while the list is watched.
  - Files must compare the original account, revision and saved value after preparation. OS checks revisions on setting changes. A file operation can race a later setting change.
- 2026-12-27T18:08Z Prepared accounts.read() with a separate bounded read and the watch parser. Calls return value or unknown and send changes to all windows. A superseding check, watch notification or end invalidates the pending result.
  - I will hold open an old copy while a new one is published and replay the separate Settings and Files processes with delayed notifications.
- 2026-12-27T18:09Z The first run passed types. Two new tests needed fixes for a shadowed name and for isolating notifications from ancestor folders.
  - Apps review identified the reverse open order too. An earlier watch can open the replacement while a later check holds the old file. Keep the first observation, reject the other and reread after the overlap, without assuming account revisions are comparable across accounts.
- 2026-12-27T18:10Z Types and all seven new tests passed. In the reverse order the watcher saw off at 9 while the check held on at 8. The check returned unknown, and the next watch reading remained at 9.
  - In the other order the fresh check told 9 first and the late watcher could not publish 8. End, loss, timeout and malformed input all returned unknown.
- 2026-12-27T18:10Z checked: Read after the request even if an earlier read is in flight. Return a checked reading or an explicit unavailable outcome. A timeout, lost watch, absent or malformed file must never return the old on value as fresh.
- 2026-12-27T18:11Z The package type check and 77 tests passed, including the shared state file tests and the network reader with local stand-ins. The examples match a72bd1006.
  - In separate processes with delayed notices, Files still showed 8 on after Settings confirmed 9 off. Its check read 9 and stopped the edit. A second check went straight from 10 on to 12 on and stopped the older action. Only the unchanged and freshly prepared actions reached the recording producer.
- 2026-12-27T18:12Z Documented the public AccountReading result, the per-file check and its race with later changes. Added a case where the last window leaves as it hears the fresh row, and strengthened the overlap check to observe a third replacement even without notifications.
- 2026-12-27T18:13Z checked: Show the timing case with two independent readers and a delayed notification. Check unchanged, off and rapid off then on, including the revision. Document how Files can use the call and its limit if the account changes after the read.
- 2026-12-27T18:13Z Ready for review in the T2144 worktree. System types and all 78 tests across five suites passed without skips. The eight new checks also passed separately, including a final change to compare the original saved value in the example.
  - Call await accounts.read() while watching accounts.list. It returns a checked value or unknown. current(accounts.list) remains the cached observation. The README shows the check immediately before each dispatch.
  - This was a generated two-process trial. No installed Linux service or file operation was tested. A subsequent account change can overlap a file operation already sent.
- 2026-12-27T18:15Z I reviewed and pushed signed 3f32c72ba over ff24632d0 on kit/t2144-app-data for Kit 44. Repeated all 78 tests without skips. The OS examples matched a72bd1006.
  - The two independent processes sent only the unchanged and newly prepared work. In this run four checks took 0.27 to 0.73 ms each. The pending edit stopped on 9 off, or 12 on after missing 11 off. No Linux or installed file work.
- 2026-12-27T18:17Z Kit accepted 3f32c72ba together with T2144 for group 44 after OS T1607. The recorded examples still match the OS candidate.
- 2026-12-27T18:17Z Read and accepted with T2144 at 3f32c72ba: an explicit reading begins at once, and an uncertain moment ends as not known.
- 2026-12-27T19:01Z Kit and OS moved the shared reader from desktop group 44 to OS group 14 with T2144. Repeat the account checks after merging main.
- 2026-12-27T19:03Z On the Mac one run at the merged 8487180a0 missed a recreated account folder without a file in five seconds. The other 22 account list checks passed.
  - Six separate repeats of the same case passed in 681 to 721 ms without a timeout change. Compare the same transition on main and the candidate.
- 2026-12-27T19:07Z The combined reader passed all 82 checks twice under T2170. The empty folder case passed both times without changing its timeout. Other Mac delays are with Kit in T2052.
- 2026-12-27T20:47Z The base's fourteenth build is green in all its jobs (base run 52159072118, framework run 52162628015). It lands next; then this is closed.
- 2026-12-27T20:51Z done

## Result

On `main` with the base's fourteenth version (8cfe21dde). An app can ask for the account's present state right before it acts, and gets a reading made after the question or a plain "not known".

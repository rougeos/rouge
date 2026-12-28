---
id: T1682
title: Files — Read transfers and uncertain outcomes from the shared database
status: done
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-26T17:35Z
parent: T881
---

## Goal

After T1637, the engine writes progress and results, but the window controller still starts with the in-memory queue. Have every window read the same committed requests, progress and outcomes, including transfers from an earlier session. Keep the active speed measurement and live controls tied to the right attempt.

D529 keeps the source and destination for a transfer whose outcome needs checking. Distinguish unstarted, uncertain and answered requests. Prior sessions are evidence only. No automatic resume or changes to the presentation in T797.

## Done when

- [x] Two windows read the same committed progress and result. A grouping change, rollback, failed status write or stale command cannot make either window report a false success or change the wrong attempt.
- [x] Restart after each state and preserve both exact locations. Do not replay a transfer or expose actions on an uncertain request. Keep existing speed, cancellation, conflict, Quit and multiple-reader checks. Verify both Linux architectures.

## Log

- 2026-12-26T14:05Z started
- 2026-12-26T14:06Z Proposed reading for review. One source per queue subscribes to the committed request list and the existing meter and control updates. Matching live attempts retain their action identities. A separate immutable evidence list preserves the original request, both folder keys, target name, saved progress and result for unstarted, uncertain and answered rows without live authority.
  - If a completion write fails the durable claim stays uncertain, even if the producer reported success. Memoize decoded fields by their saved values to avoid reparsing old results on each progress sample. No schema or presentation changes.
- 2026-12-26T14:09Z The active T797 canvas supplies a fake reading and consumes only transfers and bytes per second. Its controller can accept an optional evidence list without updating that preview. The engine currently advances its meter even when saving progress fails. The new checks will hold the visible count at the last commit and prevent a full byte count from becoming a completion.
- 2026-12-26T14:14Z The first controlled run passed 21 checks plus strict Files types. Two windows kept a single attempt across rollback, regrouping and Keep Both. A refused progress sample kept its old count, and a refused result left the claim uncertain. A fresh reader recovered all three saved states and exact folder keys without dispatch.
  - The Linux-only directory check is pending. Measuring whether old history is parsed again during progress.
- 2026-12-26T14:17Z Measured one subscribed read per progress commit against the same generated histories on 1941f8c7f and the candidate. In 16 updates, 128 and 1,024 saved answers cost 4,096 and 32,768 old JSON parses respectively. Both now cost zero, with the same evidence row objects and 16 new progress parses.
  - The SQL query still visits the list. Checking whether a live count and its meter reach both windows in the same update.
- 2026-12-26T14:19Z The seven affected Files suites passed 229 local cases, with 53 platform skips. Strict types passed. Eight mounted readers took 16 queue snapshots and 16 meter observations for 16 committed updates, sharing 128 unchanged answers. A second session published an answer into a live reader without running work here.
  - Reviewing the cache lifetime so dismissed records cannot accumulate in the shared row map.
- 2026-12-26T14:22Z A targeted listener caught a gap in the first draft. Retrying a request already refused on admission briefly moved it out of the live list between the committed replacement and the engine callback.
  - The reader now waits for that handoff before classifying the record. All 14 controller cases pass, including that retry with a stale Dismiss and the ordinary Keep Both path. The cache is scoped to the latest list.
- 2026-12-26T14:23Z checked: Two windows read the same committed progress and result. A grouping change, rollback, failed status write or stale command cannot make either window report a false success or change the wrong attempt.
- 2026-12-26T14:23Z Strict Files types and 231 of 284 cases passed in seven focused suites on the Mac. The other 53 skipped for platform coverage. A late Move after Stop retained its unverified destination status, and neither an ignored UPDATE nor a refused progress write advanced the meter. Repeated JSON measurements matched the earlier counts.
  - Linux on both architectures, review and integration remain open. No schema change, presentation or automatic retry.
- 2026-12-26T14:24Z Signed and verified local 2607302c3 on kit/t1682-readings from 1941f8c7f. The handoff includes the replay, measurements and patch. Applying with T1490 must keep its common database write guard together with the handoff and affected-row checks. Awaiting coordinator integration and both Linux checks.
- 2026-12-26T14:27Z Reviewed 2607302c3 and combined it with f99374913 in an isolated checkout. Kept the shared database write guard on all five writes and checked that progress returns whether it changed the claimed row.
  - Strict Files types and 280 tests in eight suites passed on macOS. The other 61 skipped for platform coverage. Verify Linux with the navigation changes in the next run.
- 2026-12-26T14:42Z Combined the List thumbnails, Back and Forward selection, and saved transfer progress with the window placement changes. Strict Files types passed. Across 16 suites on macOS, 409 checks passed, 90 skipped and none failed.
  - This used a controlled decoder. Linux checks and a measurement with the real thumbnail reader remain open.
- 2026-12-26T15:11Z Signed d80d6c263 on kit/t1682-apps, based on 022b60835. The 15 Files paths match the staged tree. Hosted arm64 trial 51966114572 is checking compilation, unit suites, Files windows and responsiveness. Check by 15:29 UTC.
- 2026-12-26T15:20Z Hosted arm64 trial 51966114572 on d80d6c263 passed after 48 seconds of preparation and 451 seconds of checks. Clippy, types, Rust suites, 923 app checks including all 11 additions, 65 Files window checks and answering.two passed. Two app cases skipped with the helper present.
  - Each of the three racing opens showed all 22 right rows immediately. Whole run 51967195718 started on that commit for arm64 and x86_64. Check both by 16:15 UTC.
- 2026-12-26T15:30Z Applied the 15 Files paths to Kit 4d1679ffb in a separate checkout and checked their contents against d80d6c263. Strict types and 596 Files cases passed locally, including all 11 new checks. Another 96 skipped. Run 51967195718 checks the earlier Kit base on Linux.
- 2026-12-26T15:38Z The arm64 unit job of 51967195718 passed at d80d6c263. Read all 24 new and previous placement, selection, transfer and thumbnail cases. The five apps had 923 passes including 692 for Files. Two absent-helper cases skipped because the decoder is present. Window checks and x86_64 are still running or waiting.
- 2026-12-26T15:47Z At d80d6c263 run 51967195718 passed all 65 Files window checks and answering.two on arm64. All three racing opens showed the correct 22 rows. A Kit menu case missed the second click of five after Enter. It stopped the x86_64 app jobs before they started.
  - Reported the separate menu failure to Kit and restarted failed jobs at 15:44 UTC. Check the arm64 result by 16:07 UTC and both architectures by 16:39 UTC.
- 2026-12-26T16:06Z The failed menu check passed on the retry of 51967195718. All arm64 parts passed. The x86_64 build has started.
- 2026-12-26T16:23Z At d80d6c263 the x86_64 unit job passed all 923 app checks including 692 for Files. The two cases needing an absent decoder skipped. All 1,195 snapshots passed, then the log upload timed out.
  - Full run 51974696766 at 51b1cafe4 on kit/t1720-joint covers Kit build 29 with T1682, T524, T1052, T1710 and T1720. Check arm64 by 16:56 UTC and x86_64 by 17:18 UTC.
- 2026-12-26T16:27Z At d80d6c263 the final x86_64 result matched arm64. All 65 Files window cases and answering.two passed. Each of three racing opens showed all 22 intended rows with no stale or empty frame. The only failed job was the x86_64 picture log upload. GitHub reported success for 51967195718 overall.
  - Waiting for the combined branch before landing to include both delayed-listing test fixes.
- 2026-12-26T16:27Z checked: Restart after each state and preserve both exact locations. Do not replay a transfer or expose actions on an uncertain request. Keep existing speed, cancellation, conflict, Quit and multiple-reader checks. Verify both Linux architectures.
- 2026-12-26T16:45Z Verified arm64 jobs 160698979367 and 160698979448 at 51b1cafe4. All 700 Files unit cases and 71 Files window cases passed. One absence-of-helper case was skipped on this host. The remaining Linux architecture and Kit’s final landing are pending.
- 2026-12-26T17:08Z The x86_64 Files results on 51b1cafe4 match arm64. I read the 700 passing unit cases and one missing-helper skip in 160707890235 and all 71 window cases in 160707890337. Kit fixed the debug warning separately. The last two x86_64 jobs are still running.
- 2026-12-26T17:09Z Run 51974696766 also missed a click after Return in the separate Kit menu test on x86_64. Both architectures are checking the same Files sources on the repaired Kit in 51980320205 at a3b50701b. Check by 17:44 UTC.
- 2026-12-26T17:28Z I read both unit logs for a3b50701b in run 51980320205. Each architecture passed 700 Files cases, including all 32 targeted checks. One missing-helper case skipped on each because the helper was installed. Both picture jobs passed 1,331 checks. The window results are pending.
- 2026-12-26T17:35Z Merged a3b50701b into main in 657851192. The Apps trees match. Run 51980320205 succeeded. The same 71 Files window cases passed on both architectures. All three racing opens on each showed the correct 22 rows. The separate Kit menu retry passed on both.
- 2026-12-26T17:35Z done

## Result

On main in 657851192. Windows read committed transfer progress and outcomes from the same database. An interrupted request retains both locations without replaying it. The transfer UI is tracked in T797.

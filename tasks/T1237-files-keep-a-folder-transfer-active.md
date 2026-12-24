---
id: T1237
title: Files — Keep a folder transfer active through its last directory check
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T08:14Z
parent: T797
---

## Goal

T1236 found a gap after each child in which the queue had no unfinished work. A folder can also fail its last directory check after all the files arrived.

Give one request the lifetime of the whole operation. Start with the current queue and an internal producer in tests. Reuse the regular file behavior and existing work and Quit handling. Leave folder commands off and avoid choosing how to publish, clean up or recover a folder.

## Done when

- [x] Exercise a paused walk between two children and after the last write. Verify the work signal and the window survive until a final success or failure. Keep speed and credited bytes accurate across short files and an explicit retry. No automatic retries.
- [x] Keep the implementation as small as possible. Test ordinary files and moves too. Use the existing interfaces if they already express this, and show any gap before adding a new one.
- [x] Review the signed change and read both Linux results before landing. Keep actual directory writes and Stop policy separate.

## Log

- 2026-12-24T05:03Z started
- 2026-12-24T05:05Z One promise can keep the existing work and Quit handling active through the last check. A refusal clears all meter samples, which correctly drops unpublished regular-file bytes but also loses earlier successful writes.
  - Testing the same queue with controlled child boundaries, then the smallest internal way to report cumulative writes independently of optional progress.
- 2026-12-24T05:06Z Tests alone on 3becc92a1 passed work retention and delayed Finish Then Quit. They reproduced two missing counts on Linux arm64. A full disk showed zero instead of 100 already committed bytes. A failed final check showed zero instead of 305 without a progress callback.
  - The proposed internal signal belongs on the attempt result, independent of polling. A retry starts with the last confirmed count and a fresh rate history.
- 2026-12-24T05:09Z The failed-only draft also lost all 100 confirmed bytes on a first-attempt conflict. Added a controlled conflict on the first attempt and on Retry. Each has 80 unconfirmed bytes that must fall away while the request still holds work.
- 2026-12-24T05:10Z The two-file candidate keeps only committed bytes on failures and conflicts, including the first attempt. It leaves regular copies, moves and the public result unchanged.
  - At 300 B/s across short copies and a shared child the existing work signal held through the last check. Retry retained 100 committed bytes, dropped 80 temporary bytes and measured 200 B/s from new writes. Old callbacks had no effect.
  - Linux arm64 passed all 118 affected tests, Files types and 40 structure checks. The folder producer, host and clock were controlled. The regular file suites used generated operations. Replay and patch are in build/t1237. No folder commands or Stop policy changes.
- 2026-12-24T05:10Z checked: Exercise a paused walk between two children and after the last write. Verify the work signal and the window survive until a final success or failure. Keep speed and credited bytes accurate across short files and an explicit retry. No automatic retries.
- 2026-12-24T05:10Z checked: Keep the implementation as small as possible. Test ordinary files and moves too. Use the existing interfaces if they already express this, and show any gap before adding a new one.
- 2026-12-24T05:10Z blocked: Awaiting Apps review, signing and joint Linux verification.
- 2026-12-24T05:11Z Coordinator reproduced all three failed counts on d6af6c8f1 and passed all 118 affected tests with the revised code on Linux arm64. Verified both file digests, type checks and component structure. Signed 81b3b9c54.
  - The producer supplies a cumulative count on refusal, independent of any intermediate progress. The queue ignores temporary writes in the final amount. The folder producer was controlled.
- 2026-12-24T05:11Z blocked: Waiting for Kit to check the combined change on both Linux targets and land it.
- 2026-12-24T05:12Z Read by the kit coordinator and taken at 81b3b9c54, in the next tree. Types clean, Files' tests 446 pass, 0 fail on macOS; the Linux-only ones run with the tree.
- 2026-12-24T05:12Z The Kit tree at 6aeada33b matches every Apps file at 81b3b9c54. Kit reports 446 Files checks passed on macOS with 89 Linux cases skipped. T1242 will replay the actual folder walk using the new queue result.
- 2026-12-24T08:14Z I checked the reviewed code against 39eec92f5 and the landing at 6dd6c9db3. Run 51534947132 passed 656 app tests and 65 Files window checks on each Linux target. Two decoder-absence cases skipped on each.
  - Kit merged after arm64 passed. The x86_64 result came after the merge. I verified it before closing this task. T1246 records the job details.
- 2026-12-24T08:14Z checked: Review the signed change and read both Linux results before landing. Keep actual directory writes and Stop policy separate.
- 2026-12-24T08:14Z done

## Result

A directory transfer stays active until its last validation. A failure then still reaches the person.

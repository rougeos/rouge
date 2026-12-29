---
id: T2652
title: Accounts: a folder full of tiny files is once told as having room
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T21:36Z
blocked: Built and read; in image 29, whose full run is going. Closed or tried further once it is on main.
---

## Goal

The account service gives a folder that is full of tiny files more room before others read short. Its root test `a_folder_full_of_tiny_files_is_given_room_before_others_read_short` (`os/accounts/src/space/root.rs`) failed once on x86_64, in run 52586903559 on the twenty-ninth joint branch.

- No new file could be made after 207,467 files. The service still told 778 MiB as free, where the test expects 0.
- The same code passed in three other runs of that day.

To find out first: does the service tell a wrong figure at that moment, or does the test ask before the state that it judges is there?

## Done when

- [x] It is known which of the two it is, from a run that shows it
- [x] Repaired in the service or in the test, and seen red before
- [x] 20 runs of this test, all green

## Log

- 2026-12-29T20:01Z started
- 2026-12-29T20:05Z started
- 2026-12-29T20:05Z The root tests of that run are started again, and an agent looks for the cause.
- 2026-12-29T20:17Z Reproduced: the first refused file is sometimes not the last; after a sync over a thousand more fit. The figure told then is right, the test asked too early. Repeat runs of the repaired test are under way.
- 2026-12-29T20:21Z Image 29's root tests failed a second time, at the same test and line; the other 74 of its part passed. Image 29 waits for this repair.
- 2026-12-29T20:40Z The repaired test: 24 of 24 runs green, its sibling 24 of 24. In 8 of the 24 the old check would have failed. Only test code differs; one ordinary run of the root tests is under way.
- 2026-12-29T20:40Z checked: It is known which of the two it is, from a run that shows it
- 2026-12-29T20:40Z checked: Repaired in the service or in the test, and seen red before
- 2026-12-29T20:40Z checked: 20 runs of this test, all green
- 2026-12-29T20:59Z An ordinary run of the root tests is green on the final commit (run 52609355078). Ready for the coordinator to merge.
- 2026-12-29T21:02Z Coordinator: the repair is in image 29's full run (base 52612449339, accounts-root 52612449210).
- 2026-12-29T21:36Z blocked: Built and read; in image 29, whose full run is going. Closed or tried further once it is on main.

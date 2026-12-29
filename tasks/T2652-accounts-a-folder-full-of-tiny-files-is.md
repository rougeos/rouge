---
id: T2652
title: Accounts: a folder full of tiny files is once told as having room
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-29
updated: 2026-12-29T20:05Z
---

## Goal

The account service gives a folder that is full of tiny files more room before others read short. Its root test `a_folder_full_of_tiny_files_is_given_room_before_others_read_short` (`os/accounts/src/space/root.rs`) failed once on x86_64, in run 52586903559 on the twenty-ninth joint branch.

- No new file could be made after 207,467 files. The service still told 778 MiB as free, where the test expects 0.
- The same code passed in three other runs of that day.

To find out first: does the service tell a wrong figure at that moment, or does the test ask before the state that it judges is there?

## Done when

- [ ] It is known which of the two it is, from a run that shows it
- [ ] Repaired in the service or in the test, and seen red before
- [ ] 20 runs of this test, all green

## Log

- 2026-12-29T20:01Z started
- 2026-12-29T20:05Z started
- 2026-12-29T20:05Z The root tests of that run are started again, and an agent looks for the cause.

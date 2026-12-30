---
id: T2717
title: Workflow: build and test the App Store's catalog reader when it changes
status: done
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T06:52Z
---

## Goal

A change under apps/app-store/catalog-reader is built and tested by the workflow on both processors.

A run of 2026-12-30 (52672794603) was green in all four Apps jobs while this native reader did not compile on either processor. Asked for by the apps coordinator.

## Done when

- [x] A change in that folder runs its locked release build and its test file on both processors, and a push that does not touch it starts nothing more
- [x] The step is seen red with a compiler error in the reader

## Log

- 2026-12-30T03:55Z started
- 2026-12-30T03:58Z Pushed the two jobs 'catalog reader (arm64/x86_64)' on kit/t2717-catalog-reader-check. This first push does not touch the reader: checking the run skips them, then seeing them red on a compiler error and on a broken test.
- 2026-12-30T04:00Z Run 52675190023 (95d913c1f2, the workflow change alone): both catalog reader jobs skipped. Next: red with the reader's folder as at e53b8a0bae (the apps coordinator's real failure), on a throwaway commit.
- 2026-12-30T04:05Z Red seen with a compile error: run 52675503547 (38556b4d35, reader folder as at e53b8a0bae), both catalog reader jobs failed with error[E0308]. Next: a broken test.
- 2026-12-30T04:10Z Red seen with a broken test: run 52676111878 (98a9225c7f), both catalog reader jobs failed. Test reverted; the tip holds main's reader and asks for the jobs with [reader] to be seen green, with the whole run.
- 2026-12-30T04:29Z checked: The step is seen red with a compiler error in the reader
- 2026-12-30T04:29Z Green on 76652ce7d3 (run 52676858160): both catalog reader jobs, 12 of 12 tests, about 50 s a job; the rest of that run was still going at 04:29Z with nothing red. Left for the coordinator: read it and land. On main the jobs run with every kit run, as the other rules do.
- 2026-12-30T04:29Z The coordinator: on main the two jobs may run with every run, as the other rules do. They take 50 seconds beside the others and hold nothing up.
  - To land in the 79th build as one commit, once run 52676858160 is read whole.
- 2026-12-30T04:29Z checked: A change in that folder runs its locked release build and its test file on both processors, and a push that does not touch it starts nothing more
- 2026-12-30T05:04Z Run 52676858160 read job by job: 43 jobs, no failure, the reader's two included. Joined the 79th build as one commit. On main the two jobs run with every kit run; on a branch only when the reader or what builds it changes.
- 2026-12-30T06:52Z On main with the 79th build (1aee2b5fa9).
- 2026-12-30T06:52Z done

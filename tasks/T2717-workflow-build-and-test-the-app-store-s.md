---
id: T2717
title: Workflow: build and test the App Store's catalog reader when it changes
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-30T04:10Z
---

## Goal

A change under apps/app-store/catalog-reader is built and tested by the workflow on both processors.

A run of 2026-12-30 (52672794603) was green in all four Apps jobs while this native reader did not compile on either processor. Asked for by the apps coordinator.

## Done when

- [ ] A change in that folder runs its locked release build and its test file on both processors, and a push that does not touch it starts nothing more
- [ ] The step is seen red with a compiler error in the reader

## Log

- 2026-12-30T03:55Z started
- 2026-12-30T03:58Z Pushed the two jobs 'catalog reader (arm64/x86_64)' on kit/t2717-catalog-reader-check. This first push does not touch the reader: checking the run skips them, then seeing them red on a compiler error and on a broken test.
- 2026-12-30T04:00Z Run 52675190023 (95d913c1f2, the workflow change alone): both catalog reader jobs skipped. Next: red with the reader's folder as at e53b8a0bae (the apps coordinator's real failure), on a throwaway commit.
- 2026-12-30T04:05Z Red seen with a compile error: run 52675503547 (38556b4d35, reader folder as at e53b8a0bae), both catalog reader jobs failed with error[E0308]. Next: a broken test.
- 2026-12-30T04:10Z Red seen with a broken test: run 52676111878 (98a9225c7f), both catalog reader jobs failed. Test reverted; the tip holds main's reader and asks for the jobs with [reader] to be seen green, with the whole run.

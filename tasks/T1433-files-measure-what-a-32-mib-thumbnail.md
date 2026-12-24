---
id: T1433
title: Files — Measure what a 32 MiB thumbnail cache could keep across three views
status: in-progress
owner: Files picture agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:12Z
parent: T524
---

## Goal

T938 used a small allowance and two sizes. T1425 measured a larger picture in Columns. Check the proposed allowance in T939 with the existing thumbnail reader, generated pictures and all three sizes. Count the space the cache actually consumes.

## Done when

- [ ] Measure the index and files separately. Report warm hits and work repeated when returning to list and large icons after visiting column pictures. Compare with the same traversal without Columns.
- [ ] State the limits of the measurements and whether a different admission rule appears worth trying. Keep this a disposable trial with no changes to the cache policy, the design or saved user files.

## Log

- 2026-12-24T12:06Z started
- 2026-12-24T12:07Z T938 applied 2 MiB to compressed images and allowed half a MiB more for SQLite. T939 proposes 32 MiB including the index. I will count allocated blocks of a single shared index and separate image files against one 33,554,432-byte limit.
  - Use the six generated T938 JPEGs, real Files readers and 32×32, 192×192 and inferred 406×320 bounds. The column traversal will request only one selected picture at a time.
- 2026-12-24T12:11Z A 24-file rehearsal exercised all three sizes. Every repeated request was a cache hit. The 24 compressed list images held 43,024 bytes but used 98,304 allocated bytes before SQLite.
  - The full run uses 480 independent paths. All comparisons start from the same filled List and Grid index. File opens, image registrations and JPEG helper calls are native. Scrolling and the cache are supplied by the trial.
- 2026-12-24T12:12Z The first full traversal retained all 480 List and 480 Grid entries without visiting Columns. With List protected, viewing 60 selections cost 98 Grid decodes on return. Viewing 240 cost all 480.
  - A candidate that evicts older column pictures first retained every Grid thumbnail. I will repeat the trial and branch immediately after selecting to measure how many column pictures that choice loses on immediate return.

---
id: T1433
title: Files — Measure what a 32 MiB thumbnail cache could keep across three views
status: done
owner: Files picture agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:18Z
parent: T524
---

## Goal

T938 used a small allowance and two sizes. T1425 measured a larger picture in Columns. Check the proposed allowance in T939 with the existing thumbnail reader, generated pictures and all three sizes. Count the space the cache actually consumes.

## Done when

- [x] Measure the index and files separately. Report warm hits and work repeated when returning to list and large icons after visiting column pictures. Compare with the same traversal without Columns.
- [x] State the limits of the measurements and whether a different admission rule appears worth trying. Keep this a disposable trial with no changes to the cache policy, the design or saved user files.

## Log

- 2026-12-24T12:06Z started
- 2026-12-24T12:07Z T938 applied 2 MiB to compressed images and allowed half a MiB more for SQLite. T939 proposes 32 MiB including the index. I will count allocated blocks of a single shared index and separate image files against one 33,554,432-byte limit.
  - Use the six generated T938 JPEGs, real Files readers and 32×32, 192×192 and inferred 406×320 bounds. The column traversal will request only one selected picture at a time.
- 2026-12-24T12:11Z A 24-file rehearsal exercised all three sizes. Every repeated request was a cache hit. The 24 compressed list images held 43,024 bytes but used 98,304 allocated bytes before SQLite.
  - The full run uses 480 independent paths. All comparisons start from the same filled List and Grid index. File opens, image registrations and JPEG helper calls are native. Scrolling and the cache are supplied by the trial.
- 2026-12-24T12:12Z The first full traversal retained all 480 List and 480 Grid entries without visiting Columns. With List protected, viewing 60 selections cost 98 Grid decodes on return. Viewing 240 cost all 480.
  - A candidate that evicts older column pictures first retained every Grid thumbnail. I will repeat the trial and branch immediately after selecting to measure how many column pictures that choice loses on immediate return.
- 2026-12-24T12:15Z Three 480-path runs completed. List and Grid used 25,118,480 compressed bytes, 27,525,120 allocated file bytes and 172,032–176,128 allocated index bytes. SQLite reached 196,608 bytes across all views. Total sampled allocation peaked at exactly 33,554,432 bytes.
  - Without Columns all 480 List and 480 Grid thumbnails were hits. With List protected, 60 and 240 selections kept all 480 List hits but cut Grid hits to 382–383 and zero. Grid repeated 97–98 and 480 decodes. Median Grid time rose from 248 to 556 and 1,633 ms.
  - Plain recent-use eviction cost all 480 List hits at either selection count. Each of 17,591 misses ran the JPEG helper. All 79,200 file opens closed and the driver released all 39,600 registered images.
- 2026-12-24T12:15Z checked: Measure the index and files separately. Report warm hits and work repeated when returning to list and large icons after visiting column pictures. Compare with the same traversal without Columns.
- 2026-12-24T12:15Z Evicting older column pictures first kept all 480 List and Grid hits after either selection count. On immediate return to Columns this retained 31 pictures, down from 60 or 170 with List protection alone. After visiting both listings the two rules each reused 31.
  - A second 4 MiB limit on column files alone retained 23 pictures within the same total, without more Grid hits. Trying the flexible rule with shorter backtracking is worthwhile. No choice made for T939.
  - Six generated JPEG variations on private arm64 Linux tmpfs, real reader and native helper, simulated visible sets, inferred Columns bounds and a disposable SQLite worker. No personal files, UI, physical disk timing or persistence changes. The three recorded trials passed offline validation and a small replay of the review scripts.
- 2026-12-24T12:15Z checked: State the limits of the measurements and whether a different admission rule appears worth trying. Keep this a disposable trial with no changes to the cache policy, the design or saved user files.
- 2026-12-24T12:15Z blocked: Evidence and replay ready. Awaiting Apps coordinator review.
- 2026-12-24T12:18Z unblocked: Recomputed the summary and table from the three archived runs. Both matched exactly.
- 2026-12-24T12:18Z Verified the archive, all 79,200 opens and closes, all 39,600 image registrations and releases and the peak including the index. Recorded both alternatives under Open in spec 16 and T939.
- 2026-12-24T12:18Z done

## Result

At 32 MiB, protecting the grid saved 480 decodes after 240 visits in Columns. It also gave up 139 immediate hits in Columns. The replay used generated pictures in memory-backed temporary storage. Retention is still open.

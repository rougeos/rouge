---
id: T953
title: Files — Measure the cost of showing many transfers at once
status: done
owner: Files transfer agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:07Z
parent: T797
---

## Goal

A person copying hundreds of small files should still be able to use Files. T930 counted 257 notifications for 256 queued jobs. Find out what it costs to keep the compact view and transfer windows up to date.

Measure the queue with and without readers. Separate preparing the selection, doing the work, refreshing the list and computing speeds. Use a controlled producer so disk speed cannot hide time spent by Files.

## Done when

- [x] Compare 1, 16, 256 and 1,000 jobs with no reader, one reader and several readers. Measure the time and count of reads, notifications, retained jobs and how long input would wait.
- [x] Compare the cost of the host’s unfinished work summary with the cost of preparing a snapshot. Cover a conflict, cancellation and high frequency progress on two active copies.
- [x] Rank any measured delays and propose the smallest change that preserves synchronous updates, speeds, identity, per-job actions and Quit. Track an actual fix separately.

## Log

- 2026-12-23T18:03Z started
- 2026-12-23T18:06Z Measured 144 completion runs at d6579deaa in isolated Linux arm64. With 1000 jobs and four readers the median yielded run spent 506 ms preparing full snapshots and 9 ms on host summaries. Maximum event-loop gap was 1.44 ms with yields and 550 ms in a microtask burst.
  - Two controlled progress streams with 998 previous results retained took 273 ms over 482 updates with four readers. The same two active jobs alone took 2 ms. No host publication occurred on progress. Testing preparation separately and estimating a shared read.
- 2026-12-23T18:06Z At 1, 16, 256 and 1000 jobs, four full readers with host took 0.016, 0.293, 37.806 and 525.794 ms with event-loop yields. One thousand results remained until dismissal. A late full read cost 0.125 ms. Selection preparation was 2.24 ms in generated Linux folders with simulated identity reads.
  - A scratch-only shared snapshot during each synchronous notification reduced four-reader totals to 152 ms and progress to 66 ms. It still leaves a 155 ms worst-case burst. Preserve fresh reads on clock ticks, invalidation for reentrant changes, result identity and Quit. Test a real implementation separately.
  - Verified conflict, stale action, Keep Both, queued and active cancellation, Quit cancel and stop, then dismissal. No native copy, host IPC or renderer was measured.
- 2026-12-23T18:06Z checked: Compare 1, 16, 256 and 1,000 jobs with no reader, one reader and several readers. Measure the time and count of reads, notifications, retained jobs and how long input would wait.
- 2026-12-23T18:06Z checked: Compare the cost of the host’s unfinished work summary with the cost of preparing a snapshot. Cover a conflict, cancellation and high frequency progress on two active copies.
- 2026-12-23T18:06Z checked: Rank any measured delays and propose the smallest change that preserves synchronous updates, speeds, identity, per-job actions and Quit. Track an actual fix separately.
- 2026-12-23T18:07Z Reviewed the timing table and the event loop probe. With four readers and 1,000 jobs, 4,004 full reads built 4,004,000 rows. The 506 ms is cumulative work, with 1.44 ms as the median largest gap when producers yielded.
  - T955 will compare sharing one update across views with reusing rows. Keep the two active jobs’ rate calculations independent of the retained outcomes.
- 2026-12-23T18:07Z done

## Result

The measurement and follow-up are on main in 899fa72fb. Sharing one queue read across four views reduced the median total for 1,000 simulated transfers from 526 to 152 ms on Linux arm64.
T955 will compare implementations. These measurements exclude actual disk copying and window rendering.

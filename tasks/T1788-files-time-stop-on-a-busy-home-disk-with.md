---
id: T1788
title: Files — Time Stop on a busy Home disk with direct I/O
status: in-progress
owner: Transfer measurements agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:58Z
parent: T797
---

## Goal

In T1478 Stop took 19.575 seconds to settle while a second copy was running. T1785 now has useful progress with the new Home writes. Repeat the Stop comparison for Kit T1474.

Use a single disposable arm64 test clone and generated files. Keep the queue, write cap and input sizes the same. Leave the preview untouched.

## Done when

- [ ] Request Stop once on the first finalizing copy while both are active. Record when Files accepts the request and when a final result arrives. If a copy wins the race, report that result accurately.
- [ ] Reopen the folders independently and compare the originals, destinations and temporary entries with the two final results. Check shutdown and leave an offline replay.

## Log

- 2026-12-26T20:58Z started
- 2026-12-26T20:58Z I will repeat T1478 on the same sealed TEST artifact as T1785. The original queue checks the current row on the microtask after the first finalizing notice. There is only one opportunity while both calls are still outstanding.
  - The verifier will follow the actual outcome even if publication wins, then compare both folders in a second process.
- 2026-12-26T20:58Z All 30 source inputs and the T1478 queue, exercise and independent reader matched. TEST artifact 17930097292 is available locally. Memory pressure is normal and 281 GiB is available.
  - A single fresh private clone will run under both locks, with the 10 MiB/s disk ceiling and a bounded shutdown. There is no other QEMU guest.

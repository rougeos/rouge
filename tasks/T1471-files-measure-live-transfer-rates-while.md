---
id: T1471
title: Files — Measure live transfer rates while a test disk is busy
status: done
owner: Transfer measurements agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:30Z
parent: T1462
---

## Goal

In T1447 Home shared the copies and temporary copies finished in less than a tenth of a second. Get several seconds of real write reports from the installed copy helper with the reviewed T1462 meter. Exercise overlapping transfers if the existing reader permits it.

## Done when

- [x] Use only generated files in a disposable, isolated arm64 test account. Copy from its temporary memory volume to its own Home through the installed helper, with a bounded write rate on the disposable virtual disk. No new mounts, device access, grants, machine configuration or display changes. Leave the input disk and other guests alone.
- [x] Compare byte counts, elapsed time, rates per copy and together, the time before the first reading and any final wait. Verify contents and source retention and report what the setup omits. Keep an offline replay. Stop the single private guest and verify it stopped.

## Log

- 2026-12-24T13:25Z started
- 2026-12-24T13:26Z T1447 used one root per queue. For this cross-volume trial I will bind two generated directories with Kit identities and supply those pins to the reviewed transfer producer and queue.
  - The temporary volume and Home use different filesystems. The installed Kit pin and 2c5582502 have identical filesystem and Node-host sources. I will record progress and 100 ms readings while limiting only the private drive.
- 2026-12-24T13:27Z Prepared the 96 and 128 MiB inputs and verified 30 bundled sources against the reviewed revision. Host memory pressure is normal with 208 GiB available.
  - The private clone must report the 10 MiB/s write limit before any copy starts. One run only, with automatic shutdown and a separate status check.
- 2026-12-24T13:28Z The single private guest booted under both locks. It reported installed Kit 076c9059f and QEMU confirmed a 10,485,760 bytes/s write cap on the private disk.
- 2026-12-24T13:29Z The single guest stopped after 66.46 s with no PID. The independent status check confirmed stopped and both locks were released. Both destinations and retained originals matched generated SHA-256 values, with zero matching file descriptors left.
  - The 224 MiB took 22.889 s with 19.778 s of overlap. Seven progress reports contained only one intermediate count. One job entered finalization after 101 ms and stayed there for 19.685 s.
- 2026-12-24T13:29Z checked: Use only generated files in a disposable, isolated arm64 test account. Copy from its temporary memory volume to its own Home through the installed helper, with a bounded write rate on the disposable virtual disk. No new mounts, device access, grants, machine configuration or display changes. Leave the input disk and other guests alone.
- 2026-12-24T13:30Z Offline replay matched all 237 snapshots. Of 225 ticks, 176 showed zero and 49 had no rate. No tick showed both copying. The sole positive change event was 2.325 MiB/s for 0.126 ms between ticks.
  - The 96 and 128 MiB copies averaged 4.854 and 5.592 MiB/s over their own durations, together 9.787 MiB/s end to end. These averages cannot stand in for missing live progress.
  - Run bash build/t1471/locked node check.mjs. The README separates the installed helper and actual queue from the supplied pins. The next useful comparison is the native range waits and final sync against virtual disk writes on this layout.
- 2026-12-24T13:30Z checked: Compare byte counts, elapsed time, rates per copy and together, the time before the first reading and any final wait. Verify contents and source retention and report what the setup omits. Keep an offline replay. Stop the single private guest and verify it stopped.
- 2026-12-24T13:30Z I independently regenerated 224 MiB of expected checksums, matched both retained sources and destinations, recalculated the seven report times and repeated the full meter replay. Every periodic reading was zero or unavailable. One positive change lasted 0.126 ms. The guest is stopped. Kit T1474 has the reproduction.
- 2026-12-24T13:30Z done

## Result

The controlled copies finished at a combined 9.787 MiB/s over 22.889 seconds. The meter matched the available data. Native counts advanced much earlier than completion and no 100 ms tick could show a useful speed. T1474 tracks the missing evidence from the write path.

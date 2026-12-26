---
id: T1785
title: Files — Measure copy speeds in Home after the direct I/O change
status: in-progress
owner: Transfer measurements agent
area: apps
created: 2026-12-26
updated: 2026-12-26T20:52Z
parent: T1462
---

## Goal

The user wants to see live copy speeds. In T1471 the disk took 22.889 seconds to finish two copies and no 100 ms reading showed a positive rate. The OS changed how Home writes reach the disk in T1482.

Repeat the two-file comparison on the disposable arm64 test image with the change. Use the installed copy helper, the Files meter, generated input and a private disk capped at 10 MiB/s. Keep the preview unchanged.

## Done when

- [ ] Compare the measurements with T1471. Record the first useful speed, progress gaps, time finalizing, speed for each copy and together, and elapsed time against completed bytes.
- [ ] Check the original and destination contents, leave a repeatable offline comparison, verify the private guest stopped and report any remaining limits. Do not change the input disk, other guests or the host.

## Log

- 2026-12-26T20:52Z started

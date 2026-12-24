---
id: T1474
title: Files needs progress it can measure on a busy Home volume
status: queued
owner: coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T13:30Z
parent: T1471
---

## Goal

T1471 copied two generated 96 and 128 MiB files from tmpfs into a disposable arm64 account on btrfs. The virtual disk was limited to 10 MiB/s. Kit 076c9059f reported 96 MiB and 82 MiB within 101 ms. The first copy then spent 19.685 s in finalization. Both finished intact after 22.889 s overall.

Of 225 timer ticks, 176 measured zero and 49 had too little information for a rate. The only positive rate lasted 0.126 ms. Files cannot infer activity between reports. This blocks the rates requested in T797 on this path.

## Done when

- [ ] Compare the native completed byte count, range waits, final sync and callbacks with actual write timing on a controlled Home volume. Identify which layer accounts for the discrepancy and how this differs from the T847 and T914 trials.
- [ ] Give Files useful progress during the copy or an explicit indication that only buffered counts are available. Preserve final confirmation, source safety, cancellation and the cheap shared copy path. Report what a rate may honestly describe and check the real service again.

---
id: T1447
title: Files transfers on the installed system
status: done
owner: Files transfer agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:45Z
parent: T797
---

## Goal

Compare the current Files transfer queue and speed meter with ordinary generated copies in a private arm64 guest. Use the reviewed Files sources on main and the installed Kit interface. Work independently of the design in T797.

## Done when

- [x] Record progress events, sampled speeds, simultaneous copies, an ordinary same-volume move and final results. Confirm every completed destination and the expected source disposition. Report measurements separately from any assumptions about slow volumes.
- [x] Keep generated files and processes private, the trial short and the guest stopped afterwards. No user files, windows, synthetic input or new grants. If an interface is missing, report the precise gap.

## Log

- 2026-12-24T12:38Z started
- 2026-12-24T12:40Z The approved sealed arm64 image from run 51564225700 is present. Before cloning the host had 60 GiB available and normal memory pressure.
  - The installed Kit pin 076c9059f and 6f1f9640f match for the filesystem package and Node host. I will check the native exports in the guest and record the actual Files queue on every change and 100 ms tick.
- 2026-12-24T12:42Z Validated 34 bundled source inputs against 6f1f9640f. The guest trial queues two files in Home and moves a third. A separate controller will queue two more on the test account’s runtime volume, as Home may share extents. The maximum combined logical size of originals and results is 115 MiB.
- 2026-12-24T12:43Z The guest stopped after 29.30 s. A second status check found it stopped with the process gone. Both locks were released and T1449 was notified.
  - Home returned shared copies for 2 and 3 MiB and confirmed the 1 MiB move. The runtime folder gave 24 and 28 MiB byte copies. Both pairs had overlapping native requests, yet all completed before the first 100 ms tick. No individual or combined rate was available.
- 2026-12-24T12:45Z I compared the short transfers with the T914 recordings in the main transfer meter, sampling every 100 ms. The combined rate appeared only once both copies had a measured interval. All 54 meter and queue cases passed. No value for a short shared copy is expected.
- 2026-12-24T12:45Z The offline verifier regenerated all five file hashes and confirmed each final path and source. Both caches closed with zero matching descriptors. All 18 snapshots lacked a numeric speed. At each first completion the other copy was still discovering.
  - The Home copies overlapped for 7.177 ms, the temporary copies for 3.394 ms. Both ordinary copies reported zero then full bytes and finished at fraction 1. The Home results had no fraction. These are overlapping requests. Sustained rates and the visual design remain untested.
- 2026-12-24T12:45Z checked: Record progress events, sampled speeds, simultaneous copies, an ordinary same-volume move and final results. Confirm every completed destination and the expected source disposition. Report measurements separately from any assumptions about slow volumes.
- 2026-12-24T12:45Z checked: Keep generated files and processes private, the trial short and the guest stopped afterwards. No user files, windows, synthetic input or new grants. If an interface is missing, report the precise gap.
- 2026-12-24T12:45Z blocked: Ready for Apps review. The saved event and file checks pass offline.
- 2026-12-24T12:45Z unblocked
- 2026-12-24T12:45Z Recomputed the evidence manifest and the five generated content hashes. The restored transfer records matched the full summary, including zero open file descriptors at close, and no rate for any of the 18 snapshots.
- 2026-12-24T12:45Z done

## Result

Home shared the two copies and moved a third file with its identity intact. Two temporary files copied 52 MiB normally. No operation ran for the 100 ms needed to sample speed. The separate slow-volume replay gave 3.64 and 20 MiB/s together at 1.2 seconds. No visible window was tested.

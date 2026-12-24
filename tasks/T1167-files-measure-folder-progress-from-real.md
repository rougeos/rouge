---
id: T1167
title: Files — Measure folder progress from real copy callbacks
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:59Z
parent: T797
---

## Goal

T1165 reproduced a freeze with generated readings. A short copy can deliver its first and last count in one turn. A shared copy can finish without any progress callbacks. Check what the folder meter can truthfully show when those cases are common.

Use generated files and scratch destinations only. Make no change to the live transfer queue or folder naming.

## Done when

- [x] Trace real Kit callbacks for a group of small files, empty files and a conflict. Confirm the bytes at the destination. Record what can be learned about shared copies and precisely which cases were available.
- [x] Replay the trace through the existing meter as one transfer. Compare the meter to actual write counts. Separate real intervals from any paced replay. Report a minimal solution if a folder never shows speed while writes continue.

## Log

- 2026-12-24T01:55Z started
- 2026-12-24T01:56Z Found a matching stamped Mac module and the Linux arm64 host used for T1096. Using generated small files with a byte comparison, a separate empty file and a competing name. Will keep the real clock distinct from paced replay.
- 2026-12-24T01:57Z The stamped Mac module made 64 real APFS shared copies of 64 KiB each. All 4 MiB matched, with zero reported write bytes, no progress callbacks and no speed. The empty file and existing destination were verified separately. Linux arm64 uses the T1096 module with an earlier native progress implementation.
- 2026-12-24T01:58Z On Linux arm64 tmpfs, each of 64 short writes delivered copying zero, copying 65,536, then finalizing 65,536. The unpaced run finished in 6.80 ms and correctly had no measured speed.
  - Adding deliberate 40 ms pauses between real calls stretched that second run to 2.945 seconds. Cumulative progress gave a rate after 1.035 seconds. Forwarding every child finalization kept the final byte count but no speed.
- 2026-12-24T01:58Z checked: Trace real Kit callbacks for a group of small files, empty files and a conflict. Confirm the bytes at the destination. Record what can be learned about shared copies and precisely which cases were available.
- 2026-12-24T01:58Z The paced folder ended at 1,409,571 B/s. The last two seconds held 44 whole completions, or 1,441,792 B/s. The difference is under one file. Measuring across the adjacent completion boundaries gave 1,409,167 B/s.
  - The separate replay with 40 ms inserted between recorded bursts ended at 1,634,607 B/s. One cumulative copying count worked with the existing meter. Empty and shared successes count as items. An occupied name adds nothing. No claim about slow media or current Linux disk accounting.
- 2026-12-24T01:58Z checked: Replay the trace through the existing meter as one transfer. Compare the meter to actual write counts. Separate real intervals from any paced replay. Report a minimal solution if a folder never shows speed while writes continue.
- 2026-12-24T01:59Z done

## Result

Reviewed the callback traces and recomputed the rates. All 64 shared copies on the Mac finished with zero bytes written. The Linux run with deliberate pauses gave 1,409,571 bytes per second against 1,409,167 over the nearest file boundaries.

Use one cumulative count across files. Reserve finalizing for the whole folder. The Linux native module predates the latest disk accounting change. This verifies the callback pattern, with slow media still untested.

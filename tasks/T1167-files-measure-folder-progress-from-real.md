---
id: T1167
title: Files — Measure folder progress from real copy callbacks
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:57Z
parent: T797
---

## Goal

T1165 reproduced a freeze with generated readings. A short copy can deliver its first and last count in one turn. A shared copy can finish without any progress callbacks. Check what the folder meter can truthfully show when those cases are common.

Use generated files and scratch destinations only. Make no change to the live transfer queue or folder naming.

## Done when

- [ ] Trace real Kit callbacks for a group of small files, empty files and a conflict. Confirm the bytes at the destination. Record what can be learned about shared copies and precisely which cases were available.
- [ ] Replay the trace through the existing meter as one transfer. Compare the meter to actual write counts. Separate real intervals from any paced replay. Report a minimal solution if a folder never shows speed while writes continue.

## Log

- 2026-12-24T01:55Z started
- 2026-12-24T01:56Z Found a matching stamped Mac module and the Linux arm64 host used for T1096. Using generated small files with a byte comparison, a separate empty file and a competing name. Will keep the real clock distinct from paced replay.
- 2026-12-24T01:57Z The stamped Mac module made 64 real APFS shared copies of 64 KiB each. All 4 MiB matched, with zero reported write bytes, no progress callbacks and no speed. The empty file and existing destination were verified separately. Linux arm64 uses the T1096 module with an earlier native progress implementation.

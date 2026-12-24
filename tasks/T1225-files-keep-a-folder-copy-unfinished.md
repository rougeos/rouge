---
id: T1225
title: Files — Keep a folder copy unfinished after retrying one file
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:34Z
parent: T1219
---

## Goal

When a destination filled in T1219, two files arrived, the third failed and the fourth never started. After making space a person could retry the third file. Check what the transfer meter can honestly tell them about the whole folder.

Replay the existing observations through T1165 and T1167. Keep the trial in scratch. Folder naming, Stop and recovery policy stay open.

## Done when

- [ ] Check the progress, speed and completion across failure, retry, a late reading from the failed attempt and the unvisited fourth file. Include an edited sibling and a refused retry.
- [ ] Compare against the captured bytes. Separate unknown counts from zero, show which events are simulated and record a bounded replay. Identify any missing signal needed before folder copies can ship.

## Log

- 2026-12-24T04:34Z started
- 2026-12-24T04:34Z Found a limit of the T1219 data. Queue records preserve phases and credited bytes but no per-callback times. I will replay those counts without assigning them a storage speed, use T1167 as a real timed control, and isolate any late reading or later child as a scripted event.

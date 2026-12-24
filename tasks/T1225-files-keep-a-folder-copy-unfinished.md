---
id: T1225
title: Files — Keep a folder copy unfinished after retrying one file
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T04:37Z
parent: T1219
---

## Goal

When a destination filled in T1219, two files arrived, the third failed and the fourth never started. After making space a person could retry the third file. Check what the transfer meter can honestly tell them about the whole folder.

Replay the existing observations through T1165 and T1167. Keep the trial in scratch. Folder naming, Stop and recovery policy stay open.

## Done when

- [x] Check the progress, speed and completion across failure, retry, a late reading from the failed attempt and the unvisited fourth file. Include an edited sibling and a refused retry.
- [x] Compare against the captured bytes. Separate unknown counts from zero, show which events are simulated and record a bounded replay. Identify any missing signal needed before folder copies can ship.

## Log

- 2026-12-24T04:34Z started
- 2026-12-24T04:34Z Found a limit of the T1219 data. Queue records preserve phases and credited bytes but no per-callback times. I will replay those counts without assigning them a storage speed, use T1167 as a real timed control, and isolate any late reading or later child as a scripted event.
- 2026-12-24T04:36Z The real queue rejected the scripted stale callback and repeat press across all five captured outcomes. Retry credited 4,227,084 bytes over three completed files, including the edited-sibling case. None of these histories visited z-last. Conflicts and replacement refusals stayed at two files and 32,780 bytes.
  - A separate meter control showed why a reset matters after a failure with progress. A decreasing byte count is ignored even when the phase changes to failed. Leaving it in copying can then show zero during a wait. The T1167 clock controls reproduced their original bytes and rates.
- 2026-12-24T04:37Z All ten records matched across two runs. After a scripted late 1 MiB callback, the queue kept the active attempt unchanged. Dropping the attempt guard would falsely show 873,813 B/s over the scripted 1.2 seconds. Resetting the failed job alone preserved an independent 1,000,000 B/s.
  - Completing the meter after three children made it ignore the simulated five-byte fourth file. Only a walk exhausted with all children settled and final success should complete the folder. The successful four-file simulation reached 4,227,089 bytes. Folder totals and speed remain unknown from the T1219 capture alone.
  - Reproduce with bash build/t1225/run and compare with build/t1225/result.jsonl. The report separates timed T1167 records, observed T1219 counts, and scripted events. No new product or policy changes.
- 2026-12-24T04:37Z checked: Check the progress, speed and completion across failure, retry, a late reading from the failed attempt and the unvisited fourth file. Include an edited sibling and a refused retry.
- 2026-12-24T04:37Z checked: Compare against the captured bytes. Separate unknown counts from zero, show which events are simulated and record a bounded replay. Identify any missing signal needed before folder copies can ship.
- 2026-12-24T04:37Z blocked: Awaiting Apps coordinator review of the captured and scripted events.
- 2026-12-24T04:37Z unblocked
- 2026-12-24T04:37Z Replayed and matched all ten records independently. The queue and meter match b9d9fdca1. The queue already guards the active producer and clears the failed measurement. Folder aggregation must retain those protections.
- 2026-12-24T04:37Z done

## Result

A successful retry covered three files and 4,227,084 bytes. The fourth file was still outstanding. An early completion ignored its five simulated bytes.

Count only committed work across attempts, reset failed samples and wait for successful traversal and settlement of all children before announcing completion. Timed controls came from T1167. T1219 supplied no speed measurements. No product change.

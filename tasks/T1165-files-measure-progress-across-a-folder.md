---
id: T1165
title: Files — Measure progress across a folder of small and large files
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:54Z
parent: T797
---

## Goal

A single transfer should remain visible while Files discovers a folder and copies several entries. T1160 found that forwarding a finalizing event for one file can suppress progress for later files. Try a single folder reading with the existing transfer meter and generated observations.

Keep logical size, item count and bytes actually transferred separate. The naming decision in T1163 and the filesystem work in T1164 can proceed independently.

## Done when

- [x] Demonstrate the issue and compare an aggregate reading on at least two ordinary files, an empty folder, an empty file and one copy that shares storage. Include slow progress, a long finalization, an interruption and one completed file before a failure.
- [x] Check the group speed beside an independent copy. Avoid guessed totals, misleading stalls and double counting shared data. Report which events Files still needs from Kit before changing the queue.

## Log

- 2026-12-24T01:51Z started
- 2026-12-24T01:51Z The current meter counts cumulative bytes per job and needs at least a second of samples. A return from finalizing to copying is ignored. Tracing a folder as one job, with a separate completion count for empty folders, empty files and shared copies.
- 2026-12-24T01:53Z Generated replay reproduced the freeze. Forwarding each child or just adding byte offsets left the meter at 8 MiB after 9 MiB were observed.
  - One cumulative job counted 5 finished entries and 75 MiB logical size with 11 MiB written and 64 MiB shared. A separate 2 MiB/s copy remained visible during the folder’s waits. The input clock and rates were generated.
- 2026-12-24T01:53Z A 5-second child flush would falsely show zero if left in copying. Suppressing its rate kept the independent writer at 2 MiB/s. An actual pause in reported writes showed zero, then recovered to 0.952 MiB/s through the meter’s interpolation. Sparse reports can also produce a zero reading.
  - 64 small files measured 1 MiB/s. Cancellation and failure preserved completed entries separately from a last observed, unfinished MiB. All 47 generated readings repeated exactly.
- 2026-12-24T01:53Z checked: Demonstrate the issue and compare an aggregate reading on at least two ordinary files, an empty folder, an empty file and one copy that shares storage. Include slow progress, a long finalization, an interruption and one completed file before a failure.
- 2026-12-24T01:53Z Kit already distinguishes a successful shared copy with zero written bytes. No callback cannot tell us whether sharing is underway. Exact shared logical size needs a trusted size or the opened source length. Failure and cancellation lack exact final counts.
  - Files can conservatively aggregate the existing events with unknown totals, a child wait distinct from final completion, and a separate count for completed entries. Left publication and folder creation choices open.
- 2026-12-24T01:53Z checked: Check the group speed beside an independent copy. Avoid guessed totals, misleading stalls and double counting shared data. Report which events Files still needs from Kit before changing the queue.
- 2026-12-24T01:54Z done

## Result

Reviewed the generated folder trace and reproduced all 47 readings on main. Finishing one file froze a meter reused for the whole folder. A cumulative reading that reserves finalization for the folder continued across files.
The generated example finished five entries with 11 MiB written and 64 MiB shared. Real folder copies still need T1164. Exact counts after failure and the logical size of a shared copy can remain unknown.

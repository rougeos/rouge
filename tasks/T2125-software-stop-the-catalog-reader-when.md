---
id: T2125
title: Software — Stop the catalog reader when its worker ends
status: done
owner: apps-reader-exit
area: apps
created: 2026-12-27
updated: 2026-12-27T16:23Z
parent: T2069
---

## Goal

T2106 stopped an import on request. Check what happens if the worker ends while Software stays open and the native helper still has output to send.

Use a generated catalog and the checkout reader. Compare normal completion, cancellation and an unexpected worker exit. Keep unfinished results private.

If a helper outlives the worker, try a bounded way to close it and replay the same cases. Keep the installed checks in T2069.

## Done when

- [x] Record helper exit and timing for each case, with an independent observer and a cleanup deadline. Check that a second import can complete.
- [x] Show which process owns shutdown and whether partial data can replace a complete result. Give a replay and identify which installed checks remain.

## Log

- 2026-12-27T16:18Z started: Comparing a complete read, explicit cancellation and a worker that stops midstream while the app stays open. Checking the helper and published results separately.
- 2026-12-27T16:19Z The earlier cancellation trial spawned the reader on the app thread. I am comparing that ownership with a Node worker that starts it. A separate process will watch the helper while the app stays open.
- 2026-12-27T16:21Z When the Node worker launched the helper and ended unexpectedly, the Mac reported helper exit promptly. The exited process remained unreaped through the next import while the app stayed open.
  - The private comparison keeps the child handle and cancellation signal on the app thread. This cleared the child after worker exit and retained the previous complete rows.
- 2026-12-27T16:22Z Three paired Mac replays paused after 128 rows. A separate observer checked the helper against a one second deadline. Each retry completed in the same live app.
  - After forced worker exit the worker-owned helper stopped in 0.33 to 0.36 ms. Its process entry remained through the next import in every run. With app ownership the entry cleared in 0.60 to 0.62 ms.
  - Median app-owned helper exit times were 3.05 ms after resuming, 0.40 ms after cancel, 0.58 ms after terminating the worker and 2.71 ms after resuming the retry.
- 2026-12-27T16:22Z checked: Record helper exit and timing for each case, with an independent observer and a cleanup deadline. Check that a second import can complete.
- 2026-12-27T16:22Z The live app retained the child handle, stopped the helper on worker exit and waited for close. It kept one unacknowledged chunk in transit.
  - Both interruptions published zero rows. Two readers showed just the peer after a revision change. The old complete results returned only with matching source information. A retry updated both readers once.
  - Replay and evidence are in build/t2125. Run python3 -B build/t2125/replay on the Mac. T2069 still needs both signed Linux builds, access, limits, app exit and installed search checks.
- 2026-12-27T16:22Z checked: Show which process owns shutdown and whether partial data can replace a complete result. Give a replay and identify which installed checks remain.
- 2026-12-27T16:23Z I replayed the paired Mac trial. The worker-owned helper exited in 0.31 ms and was still a zombie 207 ms later at the next successful import.
  - With the app holding the handle, the helper disappeared in 0.61 ms. No interruption published rows. All helpers were gone at the end.
  - The default Kit app runs JavaScript in its own worker. Check the nested case on Linux before using this in a real import.
- 2026-12-27T16:23Z done

## Result

In the Mac trial, an interrupted worker could leave an exited catalog reader in the process table. Keeping the child handle in the longer-lived app context let Software collect it immediately.

The complete index survived both interruptions. The next import finished while the app stayed open. T2069 retains the installed checks.

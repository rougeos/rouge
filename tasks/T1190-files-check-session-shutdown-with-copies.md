---
id: T1190
title: Files — Check session shutdown with copies and file dialogs still open
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T02:57Z
parent: T856
---

## Goal

OS T878 gives each program five seconds after a stop request. The Kit closing callback has a shorter 200 ms budget. Check the existing Files handler on main with T1103 connected. Include a large group of waiting jobs, a running copy, another browser visit and pending Open or Save requests.

Use only generated files and a controlled session end, in an isolated trial. No actual sign-out, restart or change to the host session. Keep the installed session check in T859.

## Done when

- [x] Measure the time to stop new work, dispose the requests and preserve the saved window. Compare an idle session with realistic and larger waiting groups. Identify any repeated work or late dispatch.
- [x] Verify what remains on disk following interruption. Distinguish the closing callback, returning from the copy and the full process exit. Document reproducible evidence and any limits for the real sign-out check.

## Log

- 2026-12-24T02:46Z started
- 2026-12-24T02:46Z The session stops queue admission first, aborts up to two producers, marks each waiting item canceled, disposes dialogs and closes SQLite synchronously. Kit can finish the process before a producer replies. I am timing the callback, acknowledgments and process exit separately with the real queue and generated Linux files.
- 2026-12-24T02:49Z The first bounded Linux slot wait expired after 90 seconds without a sample. The replay runs each Files session in its own process, with database and destination checks from the parent after exit. I am retrying through the same shared lock.
- 2026-12-24T02:50Z A controlled queue-only count on the Mac admitted two producers and stopped dispatch before their abort listeners ran. A 100,000-item selection took 264 ms to admit and 79 ms in end() in this run. It recorded one cancellation per waiting row, notified once on end and once per later reply. The two late scheduler calls dispatched nothing and published nothing to Kit. Linux session timings still pending.
- 2026-12-24T02:51Z The first arm64 session stopped two 32 MiB writes at 1 MiB each, canceled 30 waiting jobs and disposed both Open and Save as failed. The handler returned after 0.85 ms and Kit acknowledged after 0.88 ms. Native replies arrived by 1.27 ms. Neither destination appeared. Holding successful replies until after shutdown instead preserved both completed files byte for byte. The parent reopened the saved window key and read back the selection proof, path, direction and size.
- 2026-12-24T02:53Z In 30 isolated Linux sessions, the median closing callback took 0.23 ms idle and 0.52, 1.38 and 6.64 ms with 32, 2,000 and 10,000 jobs. At 10,000, Kit acknowledged by 16.44 ms at worst. Both producers had returned by 22.27 ms and the parent observed exit by 31.34 ms. The test process waited for producers for measurement. No late dispatch, extra work report, lost window or unexpected destination in the 30 sessions.
  - A separate stress trial checks the wait for the callback itself if the event arrives during a single very large queue admission.
- 2026-12-24T02:54Z The stress replay exposed a delay before callback entry. When a closing request was queued at the start of admitting 100,000 generated files, three of six runs exceeded 200 ms to acknowledgment. The slowest took 308.77 ms. Even with Kit refusing the first publication one run took 264.70 ms, including only 0.55 ms in closing itself.
  - Every callback in 42 arm64 sessions finished under 82 ms from entry. The saved window and existing destination survived throughout. There was no late dispatch. A process actually ended at the deadline can miss later producer replies. Volumes without unnamed temporary files may leave a hidden incomplete copy.
  - Replay and timing breakdown in build/t1190/README.md. Investigate bounded staging before one admission and avoiding per-row meter work on session end. The installed session, slower media and actual process stop remain with T859.
- 2026-12-24T02:54Z checked: Measure the time to stop new work, dispose the requests and preserve the saved window. Compare an idle session with realistic and larger waiting groups. Identify any repeated work or late dispatch.
- 2026-12-24T02:54Z checked: Verify what remains on disk following interruption. Distinguish the closing callback, returning from the copy and the full process exit. Document reproducible evidence and any limits for the real sign-out check.
- 2026-12-24T02:57Z Replayed 36 independent Linux arm64 sessions. The handler kept the saved window and finished within 14 ms through 10,000 transfers. Already committed copies remained intact and no waiting copy started after shutdown.
  - At 100,000 transfers all four shutdowns queued at the start of insertion took 308 to 485 ms to acknowledge, including two refusals of the work request. The handler itself always returned within 100 ms. T1192 covers the preceding delay.
- 2026-12-24T02:57Z done

## Result

The existing Files handler passed the disk and window checks with generated files. The session can still miss its 200 ms deadline while Files prepares a very large group.

T1192 measures how to interrupt preparation safely. T859 retains the installed sign-out check. This trial used memory-backed storage and a controlled stop.

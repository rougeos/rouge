---
id: T2095
title: Files — Restoring a backup must never restart a file transfer
status: done
owner: apps-restore-transfers
area: apps
created: 2026-12-27
updated: 2026-12-27T14:51Z
parent: T856
---

## Goal

A backup may contain a request that was pending or running when it was saved. Confirm that launching Files with that saved database never repeats the operation, even after a second launch.

Use generated data, the real transfer startup code and a controlled producer. Exercise the queue, which the T2090 migration trial left out. Keep the app and previews unchanged.

## Done when

- [x] Restore the old records into a fresh session and exercise the path that could start a transfer. Prove zero starts for older work, including after another restart.
- [x] A new explicit request still works once. Include the negative control, replay and limits of the trial.

## Log

- 2026-12-27T14:47Z started: Run the Files transfer startup and queue against a generated v7 backup in independent sessions. Count starts with a controlled producer and compare the restored rows.
- 2026-12-27T14:48Z Files constructs the queue at startup, before opening a browser. Only a committed request with a current session claim can start a producer. I will attach the counter at construction and check the live reader as well as the saved rows.
- 2026-12-27T14:50Z A generated v7 snapshot captured a pending copy, two claims and two answers. All five finished or were answered before the original process exited. Restoring that backup and launching twice produced zero starts.
  - The live controller classified the old rows as unstarted, uncertain or answered. The pending copy had finished after the snapshot. Its saved status describes the backup time only.
  - An unresolved conflict was canceled when the original live queue ended. The restored conflict stayed unchanged as history. Every restored claim was refused.
- 2026-12-27T14:50Z checked: Restore the old records into a fresh session and exercise the path that could start a transfer. Prove zero starts for older work, including after another restart.
- 2026-12-27T14:51Z My independent replay ran the real launch, transfer queue and live reader on the Mac. The five rows stayed unchanged after restoring, restarting and submitting a separate request. The new request alone ran once. In a second restored database the check caught an intentionally resubmitted copy under a different ID.
  - The control used a generated SQLite backup and a counting producer. No user files moved and no installed backup service was involved.
- 2026-12-27T14:51Z Replay with python3 -IB build/t2095/replay.py. A rolled-back submission started nothing. An explicit new copy was claimed and answered once. On the next launch all six rows remained history.
  - An intentionally wrong re-enqueue on a separate restore assigned a new ID. The check caught the repeated operation by its exact names and locations.
  - This exercised Files startup, Kit LiveDb, the actual queue and mounted controllers. The producer and host were controlled. No real transfer, GUI, migration or OS backup service ran.
- 2026-12-27T14:51Z checked: A new explicit request still works once. Include the negative control, replay and limits of the trial.
- 2026-12-27T14:51Z done

## Result

The Files queue left all five restored requests alone, including after a restart. One new explicit request ran once. The trial caught a deliberately repeated copy under a fresh ID.

A pending request had finished after the backup. Its saved status describes the backup time only. The trial used a generated snapshot with a counting producer. The installed backup service remains to be checked.

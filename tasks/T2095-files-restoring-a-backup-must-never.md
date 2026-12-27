---
id: T2095
title: Files — Restoring a backup must never restart a file transfer
status: in-progress
owner: apps-restore-transfers
area: apps
created: 2026-12-27
updated: 2026-12-27T14:47Z
parent: T856
---

## Goal

A backup may contain a request that was pending or running when it was saved. Confirm that launching Files with that saved database never repeats the operation, even after a second launch.

Use generated data, the real transfer startup code and a controlled producer. Exercise the queue, which the T2090 migration trial left out. Keep the app and previews unchanged.

## Done when

- [ ] Restore the old records into a fresh session and exercise the path that could start a transfer. Prove zero starts for older work, including after another restart.
- [ ] A new explicit request still works once. Include the negative control, replay and limits of the trial.

## Log

- 2026-12-27T14:47Z started: Run the Files transfer startup and queue against a generated v7 backup in independent sessions. Count starts with a controlled producer and compare the restored rows.

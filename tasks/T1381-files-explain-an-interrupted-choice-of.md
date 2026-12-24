---
id: T1381
title: Files — Explain an interrupted choice of transfer destination
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:06Z
parent: T1376
---

## Goal

T1376 found a new listing can silently end a pending Copy To or Move To choice in the same folder. Have the controller report the existing stale listing outcome for a changed listing during that choice. Preserve explicit cancellation, genuine navigation, and all safety checks.

Keep the interface and the transfer queue unchanged. A fresh press can start a new choice.

## Done when

- [ ] Cover a new entry, unrelated image edit, same-name replacement, actual cancel and navigation away and back. Check both Copy To and Move To, resize, a delayed answer, a new press and a job already running.
- [ ] Review the change against T1376 and run the relevant checks on both Linux architectures before landing. No automatic retry or new design.

## Log

- 2026-12-24T10:04Z started
- 2026-12-24T10:06Z The current hook discards every result when a listing changes. I will separate the browser visit from the displayed listing and exercise late delivery on both sides of queue admission before altering the hook.

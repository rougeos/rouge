---
id: T2168
title: Settings — Recheck notification answers after an app is replaced
status: in-progress
owner: apps-disk-queue
area: apps
created: 2026-12-27
updated: 2026-12-27T18:57Z
parent: T1743
---

## Goal

Use the Kit reader from T2156 with the Settings trial from T2155. When Apps reports a change, check the installation again and retire the previous visit and its pending presses.

Use generated replies and private scratch. Keep T372 design and the installed change signal in T1744 separate.

## Done when

- [ ] Replay a reinstall at the same build with delayed reads or a pending press. A stale answer must not appear for the replacement. A late reply must not cause a save for the new copy.
- [ ] Try an empty list of requests, a missing list, a confirmed first start with requests and an unavailable answer using the real reader. State which cases still need the service or its signal. Supply the replay.

## Log

- 2026-12-27T18:57Z started

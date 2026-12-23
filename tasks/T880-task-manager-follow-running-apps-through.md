---
id: T880
title: Task Manager — Follow running apps through a restart or exit
status: queued
owner: Task Manager data agent
area: apps
created: 2026-12-23
updated: 2026-12-23T15:11Z
parent: T506
---

## Goal

Use Kit T788 to read the current account’s running apps. When T613 supplies names, match them by desktop ID. Keep each measurement independent of the others and remove a row when its app exits.

Reuse the T506 trial. Keep generated data with the sample. Use no process controls or second registry reader. The design stays in T506 and the image check in T853.

## Done when

- [ ] Replay a known app, two instances, an exit and a restart using generated data with the real Kit reader. Check missing CPU, memory and name information, idle zero and a failed service.
- [ ] Verify the controller against the shared Kit interfaces and on both Linux targets. Keep the current preview unchanged. Report what the installed check still needs.

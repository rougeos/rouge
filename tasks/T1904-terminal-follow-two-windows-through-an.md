---
id: T1904
title: Terminal — Follow two windows through an environment restart
status: queued
owner: Terminal review agent
area: apps
created: 2026-12-27
updated: 2026-12-27T01:48Z
parent: T507
---

## Goal

Review the proposed Terminal interface in T826 draft 5 from the point of view of two windows. Use generated events to follow the chosen environment through a rename, detach, stop and restart. Check what a restored window can know when a session disappears.

Do not start a shell or implement a server. Keep the protocol choice and the owner’s questions open.

## Done when

- [ ] Check whether the proposed calls and frames distinguish a replay from current output, a change of size and a closed session from a dropped connection.
- [ ] Provide a private repeatable example. Name the smallest changes Apps needs and what remains for Kit and OS.

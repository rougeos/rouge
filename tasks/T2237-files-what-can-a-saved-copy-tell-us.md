---
id: T2237
title: Files — What can a saved copy tell us after an uncertain eject?
status: queued
owner: apps-copy-wake
area: apps
created: 2026-12-27
updated: 2026-12-27T22:50Z
parent: T2031
---

## Goal

A copy to an external disk finished. On wake the system cannot confirm the disk’s writes. Reopen Files and see whether the saved transfer can be tied to the disk and kept separate from a copy to the same path on another drive.

Compare a confirmed eject, a failure marked after_sleep and a missing outcome. Keep the copy result separate from the system’s permission to unplug.

## Done when

- [ ] Use the actual Files request store and generated volumes. Check what survives a new process including when two destinations share a name. Count repeat attempts and identify any ambiguity in the saved evidence.
- [ ] Compare the smallest additional evidence needed if there is a gap. Leave a repeatable case and explain what only the installed system can establish. No storage decision or change to the design.

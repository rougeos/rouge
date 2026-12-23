---
id: T1054
title: Files — Keep a new row’s Open separate from a previous default change
status: queued
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T21:17Z
parent: T1002
---

## Goal

T1002 and T1050 both changed the first render after switching rows. T1050 also requires an explicit writer from the root. Bring the two controller changes together in isolation before connecting the chooser.

If a person sets a default for one file and quickly invokes another row, the new action has to apply to that exact row once. Neither reply for the previous item should appear on the new selection. Keep the visual sample unchanged.

## Done when

- [ ] With the real controller, exercise a row invoked as selection changes while the last launch or preference write is waiting. Cover choosing an app, a folder, a stale listing, selection changes, cancellation and a late reply. No implicit save or duplicate launch.
- [ ] Run the existing row, Open and multiple selection checks with Kit’s proposed writer in an isolated test copy. Verify the tested changes are limited to the Files controller and tests. Leave T1001 and the T644 design and installed review open.

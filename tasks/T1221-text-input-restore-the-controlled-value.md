---
id: T1221
title: Text input — Restore the controlled value after a rejected edit throws
status: queued
owner: t1217-selection-refused
area: kit
created: 2026-12-24
updated: 2026-12-24T04:20Z
parent: T1218
---

## Goal

Render a controlled input whose value stays “wo”. After earlier input timers drain, send an input event for “work” at sequence 1. When onChangeText returns, Kit sends “wo” back to the host. When it throws synchronously, Kit logs the exception but never sends a correction, even after another flush.

In Files T1218, a second SQLite writer prevented Search from clearing the selection. The recorded field showed “work” while the list still matched “wo” and World.csv stayed selected. The mismatch survived releasing the writer. An earlier input timer can mask it.

## Done when

- [ ] Check the value sent to the host after synchronous failures in either change callback. Keep the exception report, newest sequence and accepted edits intact. Include a case without a previous timer.
- [ ] Coordinate with Apps to repeat the Files case. Check the shared control and preserve the behavior of uncontrolled inputs.

## Log

- 2026-12-24T04:20Z assigned: t1217-selection-refused

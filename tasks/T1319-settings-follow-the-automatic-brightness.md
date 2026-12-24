---
id: T1319
title: Settings — Follow the automatic brightness preference
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T07:41Z
parent: T498
---

## Goal

Kit T1137 now exposes the saved setting that the owner asked for in T601. Check and connect the Settings controller for that one switch. Keep the power service in charge of hardware, saving and brightness levels. Keep the design with T372.

Use the public Kit hooks and generated input. Do not change this computer’s settings or open a window.

## Done when

- [ ] Demonstrate separate states for hardware without support, no service, an unknown reading and a confirmed value. Follow external changes and recover after reconnect. Handle a refused write and a delayed or contradictory reply without falsely showing a saved change.
- [ ] Check reopening and old callbacks. Use the actual Kit implementation with generated input. Review the Settings change and verify on both Linux targets and main. Leave screen review, sensors and installation with T498.

## Log

- 2026-12-24T07:41Z started

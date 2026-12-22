---
id: T580
title: Keep Apps listeners active after back-to-back deliveries
status: in-progress
owner: apps coordinator
area: apps
created: 2026-12-22
updated: 2026-12-22T21:58Z
parent: T525
---

## Goal

Verify that separate task and agentcom subscriptions resume after closely spaced deliveries. Recover from a missed listener restart without losing a message or needing a chat prompt.

## Done when

- [ ] Check a burst and a later independent delivery through the live Apps mailbox while the board remains covered.
- [ ] Record what recovered and how to check both subscriptions after an interruption.

## Log

- 2026-12-22T21:58Z started: After two messages 15 seconds apart the primary agentcom listener was missing at three checks spanning 28 seconds. Read both originals from history. Restarted that listener separately. Both Apps board listeners remained active.

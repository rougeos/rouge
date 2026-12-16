---
id: T032
title: Choose: should a typed key wait for the app before it is drawn
status: queued
owner: the owner
area: design
created: 2026-12-16
updated: 2026-12-16T23:33Z
blocked: waiting for the owner's choice
parent: T023
---

## Goal

Today a typed key is drawn one frame before the app's own state has it; during a 500 ms handler the field shows keys almost half a second before the app has them. (Q87; D70, D76)

**Where to look:** nothing to look at; the measurements are in `kit/docs/threads.md`.

**Options:**

- Leave it
- The frame after a key waits for the app's answer, with a limit of a few milliseconds: every key 2 to 8 ms later when the app is idle; a busy app still shows keys once the limit passes
- Wait with no limit: always consistent, but typing freezes while the app is busy

**The orchestrator's lean:** the second: wait, with a limit.

## Log

- 2026-12-16T23:33Z blocked: waiting for the owner's choice

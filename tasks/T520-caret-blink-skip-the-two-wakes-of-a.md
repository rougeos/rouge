---
id: T520
title: Caret blink: skip the two wakes of a cycle that change nothing
status: queued
owner: coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T14:22Z
---

## Goal

From T476's readings. A blinking caret wakes the renderer ten times a cycle and draws a frame each time; two of the ten change nothing (the first step of the fade out is held at full opacity, the first step of the fade in at zero).

Skipping a wake whose opacity is unchanged is about ten lines in the renderer's blink code, plus a test: a fifth fewer frames for every focused field, with no change of look.

Small, and it only improves a brick: behind the bricks. Fewer than eight frames a cycle would change the look and is a design round with the owner, not this task.

## Done when

- [ ] A proposed fork patch with a test: eight frames a cycle, the pictures of a blink unchanged
- [ ] Read on a run, pushed to the fork, on main

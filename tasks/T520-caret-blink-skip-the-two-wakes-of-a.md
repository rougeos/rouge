---
id: T520
title: Caret blink: skip the two wakes of a cycle that change nothing
status: in-progress
owner: t520-caret-blink
area: kit
created: 2026-12-22
updated: 2026-12-24T04:36Z
---

## Goal

From T476's readings. A blinking caret wakes the renderer ten times a cycle and draws a frame each time; two of the ten change nothing (the first step of the fade out is held at full opacity, the first step of the fade in at zero).

Skipping a wake whose opacity is unchanged is about ten lines in the renderer's blink code, plus a test: a fifth fewer frames for every focused field, with no change of look.

Small, and it only improves a brick: behind the bricks. Fewer than eight frames a cycle would change the look and is a design round with the owner, not this task.

## Done when

- [ ] A proposed fork patch with a test: eight frames a cycle, the pictures of a blink unchanged
- [ ] Read on a run, pushed to the fork, on main

## Log

- 2026-12-24T04:33Z assigned: t520-caret-blink
- 2026-12-24T04:36Z started
- 2026-12-24T04:36Z Cause as the task says (the renderer's sample_phase wakes at each fade's first step, which holds the drawn opacity). Patch written and applying to the pin: kit/patches/rune/proposed/caret-blink-unchanged-wakes.patch; check caret.frames-a-cycle added. Branch kit/t520-caret-blink. Next: hosted job, today against patched.

---
id: T520
title: Caret blink: skip the two wakes of a cycle that change nothing
status: done
owner: t520-caret-blink
area: kit
created: 2026-12-22
updated: 2026-12-24T07:44Z
---

## Goal

From T476's readings. A blinking caret wakes the renderer ten times a cycle and draws a frame each time; two of the ten change nothing (the first step of the fade out is held at full opacity, the first step of the fade in at zero).

Skipping a wake whose opacity is unchanged is about ten lines in the renderer's blink code, plus a test: a fifth fewer frames for every focused field, with no change of look.

Small, and it only improves a brick: behind the bricks. Fewer than eight frames a cycle would change the look and is a design round with the owner, not this task.

## Done when

- [x] A proposed fork patch with a test: eight frames a cycle, the pictures of a blink unchanged
- [x] Read on a run, pushed to the fork, on main

## Log

- 2026-12-24T04:33Z assigned: t520-caret-blink
- 2026-12-24T04:36Z started
- 2026-12-24T04:36Z Cause as the task says (the renderer's sample_phase wakes at each fade's first step, which holds the drawn opacity). Patch written and applying to the pin: kit/patches/rune/proposed/caret-blink-unchanged-wakes.patch; check caret.frames-a-cycle added. Branch kit/t520-caret-blink. Next: hosted job, today against patched.
- 2026-12-24T04:59Z Read on hosted job gh-51510473455 (arm64, one runner, behaviour part main three times each).
  - Today's renderer: caret.frames-a-cycle FAIL 10.0 (50 frames in 5 s) in all three; PASS 136, FAIL 1, UNJUDGED 0.
  - With the patch: PASS 8.0 (40 frames) in all three; PASS 137, FAIL 0, UNJUDGED 0.
  - The other caret checks pass in all six, with the same opacities at the same times.
  - Head 6d512b7166 on kit/t520-caret-blink. Handed to kit-coordinator for the next pin.
- 2026-12-24T04:59Z checked: A proposed fork patch with a test: eight frames a cycle, the pictures of a blink unchanged
- 2026-12-24T05:07Z Accepted by the coordinator at 6d512b716: 8 frames a blink cycle instead of 10, three runs each way (gh-51510473455). The patch is a commit on the renderer's next pin, not pushed yet. It lands with that pin.
- 2026-12-24T07:44Z checked: Read on a run, pushed to the fork, on main
- 2026-12-24T07:44Z done

## Result

On main in e90b388d1 and with the renderer's pin fab519eed; kit run 51534947132 and desktop run 51534951840, read job by job.

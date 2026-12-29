---
id: T2496
title: Popovers: one with a field opens 4 ms later since the sixty-seventh build
status: in-progress
owner: t2418-web-door
area: kit
created: 2026-12-29
updated: 2026-12-29T01:42Z
parent: T2448
---

## Goal

A popover that has a text field shows its first frame about 10 ms after the press. In the sixty-sixth build it was 6 ms. Without a field it is 2.4 ms, as before.

Read on one hosted arm64 machine, both builds in turns, six rounds of ten tries each (gh-52411334686). It comes from the framework or the renderer: with the older compositor it is the same.

Nobody sees 4 ms. But the check that compares a popover with a field to one without is near its limit of a frame now, and was red once on arm64 (52405068224).

A guess from reading alone: a ping is answered a turn later since T2448, once what a press has set is there (`kit/packages/react/src/reconciler.ts`). The keyboard of a popover with a field may wait for that answer.

## Done when

- [ ] The cause of the 4 ms is measured, not read: which commit between a936014a4d and d3b0f05777, and what waits for what
- [ ] It is repaired without giving up what that commit repaired, or the reason why it stays is written down
- [ ] The check os.surface.field.open-soon is red for a slower opening and not for where in a frame the press fell, over 20 runs in a row on arm64

## Log

- 2026-12-29T00:05Z started
- 2026-12-29T00:36Z Bisected at each commit of the range that touches the framework (gh-52413915461, 30 opens a point, with a field / without): a936014a4d to cf21e30cb2 8.0 to 8.2 ms / 3.2; from 45d60a044c (T2448) on 9.6 to 11.2 ms / 3.2. Now taking T2448 apart (the held ping, the idle that reads twice) and checking whether the press's place in a frame is what moves.
- 2026-12-29T01:42Z What it hangs on (gh-52423224105, 30 opens each, with a field / without):
  - 66th: 6.9 / 3.1 ms; 67th: 9.1 / 4.2 ms.
  - 67th with T2448's held ping undone: 9.7 / 3.5: not the ping.
  - 67th with only T2448's new idle (inspect.rs) undone: 6.8 / 3.2, as the 66th.
  - So what moved is the check's own settle before the press, not how fast the app opens. Now measuring the opening against how long the window rested before the press (gh-52427279164).

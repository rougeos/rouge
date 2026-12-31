---
id: T2496
title: Popovers: one with a field opens 4 ms later since the sixty-seventh build
status: done
owner: t2418-web-door
area: kit
created: 2026-12-29
updated: 2026-12-29T03:19Z
parent: T2448
---

## Goal

A popover that has a text field shows its first frame about 10 ms after the press. In the sixty-sixth build it was 6 ms. Without a field it is 2.4 ms, as before.

Read on one hosted arm64 machine, both builds in turns, six rounds of ten tries each (gh-52411334686). It comes from the framework or the renderer: with the older compositor it is the same.

Nobody sees 4 ms. But the check that compares a popover with a field to one without is near its limit of a frame now, and was red once on arm64 (52405068224).

A guess from reading alone: a ping is answered a turn later since T2448, once what a press has set is there (`kit/packages/react/src/reconciler.ts`). The keyboard of a popover with a field may wait for that answer.

## Done when

- [x] The cause of the 4 ms is measured, not read: which commit between a936014a4d and d3b0f05777, and what waits for what
- [x] It is repaired without giving up what that commit repaired, or the reason why it stays is written down
- [x] The check os.surface.field.open-soon is red for a slower opening and not for where in a frame the press fell, over 20 runs in a row on arm64

## Log

- 2026-12-29T00:05Z started
- 2026-12-29T00:36Z Bisected at each commit of the range that touches the framework (gh-52413915461, 30 opens a point, with a field / without): a936014a4d to cf21e30cb2 8.0 to 8.2 ms / 3.2; from 45d60a044c (T2448) on 9.6 to 11.2 ms / 3.2. Now taking T2448 apart (the held ping, the idle that reads twice) and checking whether the press's place in a frame is what moves.
- 2026-12-29T01:42Z What it hangs on (gh-52423224105, 30 opens each, with a field / without):
  - 66th: 6.9 / 3.1 ms; 67th: 9.1 / 4.2 ms.
  - 67th with T2448's held ping undone: 9.7 / 3.5: not the ping.
  - 67th with only T2448's new idle (inspect.rs) undone: 6.8 / 3.2, as the 66th.
  - So what moved is the check's own settle before the press, not how fast the app opens. Now measuring the opening against how long the window rested before the press (gh-52427279164).
- 2026-12-29T02:05Z Against how long the window rested before the press (gh-52427279164, 20 opens a point, with a field / without).
  - No rest: 66th 8.4 / 3.8 ms, 67th 10.4 / 4.0.
  - 300 ms of rest, as a person's press: 66th 24.4 / 19.8, 67th 24.1 / 19.8: the two builds are the same.
  - So the 4 ms is where the press fell: T2448's idle waits longer, and the check pressed later after the last frame. No slower opening was found.
  - A side finding, the same in both builds: on this hosted machine, drawing in software, a press on a rested window shows its popover about 16 ms later than one pressed right after a frame. Not looked into.
  - The check now presses on a rested window (branch kit/t2496-open-soon, 34be296325); being run 20 times and with the wait for a frame put back (gh-52430324356).
- 2026-12-29T02:18Z Done, for landing: kit/t2496-open-soon at 34be296325, one test file, on kit/joint-68.
  - 20 runs in a row on arm64 green: with a field 24.3 to 25.0 ms, without 19.9 to 20.2 (limit: 16.7 apart).
  - With the wait for a frame put back (no poll asked for a popover that waits for the state): red in 6 of 6, 42.2 to 42.6 ms against 19.8 to 20.3 (gh-52430324356).
  - Not verified: x86_64, and the whole kit run.
- 2026-12-29T02:18Z checked: The cause of the 4 ms is measured, not read: which commit between a936014a4d and d3b0f05777, and what waits for what
- 2026-12-29T02:18Z checked: It is repaired without giving up what that commit repaired, or the reason why it stays is written down
- 2026-12-29T02:18Z checked: The check os.surface.field.open-soon is red for a slower opening and not for where in a frame the press fell, over 20 runs in a row on arm64
- 2026-12-29T02:20Z In the desktop's 68th build (kit/joint-68 6afd92d642): the check presses on a window at rest. 20 runs of 20 green, and 6 of 6 red with the old wait put back.
- 2026-12-29T03:19Z done

## Result

The check that looks at a window as it opens looks soon enough on a slow machine too.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.

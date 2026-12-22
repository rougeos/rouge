---
id: T485
title: Files first frame and warm starts without an open window
status: done
owner: Files launch agent
area: apps
created: 2026-12-22
updated: 2026-12-22T13:32Z
parent: T117
---

## Goal

Identify what Kit and the session need to keep a listing warm when no window is open. Trace the current launch path and propose a check separating process start, listing and first frame.

## Done when

- [x] Report the minimum missing interfaces, measurements to collect and which already exist.

## Log

- 2026-12-22T13:20Z started
- 2026-12-22T13:20Z The default Kit launcher exits when the window closes. The 200 ms closing hook is for bounded final writes. A watcher inside the current window worker cannot stay warm.
- 2026-12-22T13:21Z Reported the launch and closing paths, selection hints and a proposed session watcher.
  - Measure activation before process start through the first visible folder rows, including a change made while no window is open.
  - The existing first-frame event times a Kit commit. It does not establish the content of the first visible frame. Source review only.
- 2026-12-22T13:21Z checked: Report the minimum missing interfaces, measurements to collect and which already exist.
- 2026-12-22T13:32Z Reviewed the launch path and recorded the first-visible-rows check in spec 16 on main (eff878b8). Kit is measuring retained process costs in T486.
- 2026-12-22T13:32Z done

## Result

The current launcher exits with the last window. The proposal measures the first correct visible listing from activation.

Spec 16 is on main in eff878b8. Timing a real window remains with T117 and Kit T486.

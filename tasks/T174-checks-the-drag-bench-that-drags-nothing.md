---
id: T174
title: Checks: the drag bench that drags nothing, and a 0.01 pt flake in control sizes
status: in-progress
owner: drag agent
area: kit
created: 2026-12-18
updated: 2026-12-18T07:51Z
---

## Goal

Two small faults in the checks, found by agents on 2026-12-18. (1) tests/bench/window_drag.py presses the middle of the Files window's top, which is now the toolbar's view control, so it drags nothing and records 0 frames (found in T155). (2) The picture check checks.control-sizes fails now and then on the remote build machine by 0.01 pt ('Search, C small', text off center), on trees that do not touch it, and passes in the workflow (seen in T155 and T157).

## Done when

- [ ] The drag bench presses a part of the title bar that drags, and fails loudly when it records no frames
- [ ] The control-sizes check's 0.01 pt: the cause found (a rounding at a fractional position, or a real difference between machines) and either fixed or given a tolerance with the reason written beside it
- [ ] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T07:51Z The drag bench's press is fixed by T135's landing (b9b31acd: it presses a part of the bar that drags). Left for this task: that it fails loudly when it records no frames (to check), and the 0.01 pt flake in control sizes.
- 2026-12-18T07:51Z assigned: drag agent
- 2026-12-18T07:51Z started
- 2026-12-18T07:51Z The bench's loud failure on zero frames is in main since b9b31acd (window_drag.py exits with an error when no frame showed the window moved). The control-sizes flake is taken with T173 on kit/t173.

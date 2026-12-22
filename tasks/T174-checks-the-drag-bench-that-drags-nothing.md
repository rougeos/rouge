---
id: T174
title: Checks: the drag bench that drags nothing, and a 0.01 pt flake in control sizes
status: done
owner: drag agent
area: kit
created: 2026-12-18
updated: 2026-12-22T00:15Z
---

## Goal

Two small faults in the checks, found by agents on 2026-12-18.
- (1) tests/bench/window_drag.py presses the middle of the Files window's top, which is now the toolbar's view control, so it drags nothing and records 0 frames (found in T155).
- (2) The picture check checks.control-sizes fails now and then on the remote build machine by 0.01 pt ('Search, C small', text off center), on trees that do not touch it, and passes in the workflow (seen in T155 and T157).

## Done when

- [ ] The drag bench presses a part of the title bar that drags, and fails loudly when it records no frames
- [ ] The control-sizes check's 0.01 pt: the cause found (a rounding at a fractional position, or a real difference between machines) and either fixed or given a tolerance with the reason written beside it
- [ ] The workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T07:51Z The drag bench's press is fixed by T135's landing (b9b31acd: it presses a part of the bar that drags).
  - Left for this task: that it fails loudly when it records no frames (to check), and the 0.01 pt flake in control sizes.
- 2026-12-18T07:51Z assigned: drag agent
- 2026-12-18T07:51Z started
- 2026-12-18T07:51Z The bench's loud failure on zero frames is in main since b9b31acd (window_drag.py exits with an error when no frame showed the window moved). The control-sizes flake is taken with T173 on kit/t173.
- 2026-12-18T08:00Z Cause found: textPart (checks.mjs) treats leading ink as an icon only from 10 pt wide, counting whole device columns above an ink threshold of 40. The search icon is just under 10 pt;
  - at a fractional x (B small at 570.6, scale 2) its edge column reads 42 in light and 37 in dark, so the icon is skipped in one mode and measured as text in the other (0.21 vs 0.03 pt on main's own pictures).
  - The failing entry, 'Control sizes: compare', left main with T145. Fix: the icon's width by coverage (each column's ink against the run's peak, the edge columns counted in part).
  - On main's CI pictures, every folder at both scales: no new failure, the not-held lists unchanged, 37 rows measured differently (icon-and-label buttons and fields now measured without their icon in both modes; Search B small light 0.21 -> 0.04).
- 2026-12-18T08:26Z control-sizes cause: an icon edge column at a fractional position reads 42 light / 37 dark against ink threshold 40, so the icon measured 20 vs 19 device columns and was taken for text in one appearance only (0.21 vs 0.03 pt). textPart now measures icon width by coverage.
  - Old vs new on main's CI pictures: no new failures, measured-not-held counts unchanged. On kit/t173, run 50256637469.
- 2026-12-18T08:38Z Seen once, 2026-12-18 08:21Z, run 50254966313, unit-pictures on arm64: 'node packages/components/test/inline-text.mjs' printed its nine checks as PASS within 0.1 s and then did not exit for 60 s (stopped by the time limit);
  - the same script ended at once at scale 1 in the same job, in the branch's own run, and in the re-run of the job.
  - Node 26 in the box. If it shows again on another script: a process that hangs on exit, to look at as its own fault (the picture checks end with process.exit after synchronous work).
- 2026-12-18T08:57Z Seen 2026-12-18, main's run 50258584269, x86_64 conformance: canvas.switch FAIL, median 1.43 frames, worst 6.19, the late one the long lists example. arm64 passed the same check.
  - To look at with the weekly performance review: whether the check should print UNJUDGED on a loaded runner as the drag checks now do, or whether the rewritten examples made that entry slower to show.
- 2026-12-18T09:08Z The control sizes rounding is fixed with T173's landing (e01c094f). Left: the two one-off items logged above (a process that hung on exit; canvas.switch late on x86_64).
- 2026-12-18T10:12Z canvas.switch now failed on arm64 too, on main's run 50269128083 (the code example entry SmallApp, 6.49 frames in round 1, idle runner): it is its own task, T190.
- 2026-12-18T11:41Z Main's run 50282002598 passed x86_64 conformance too, canvas.switch included, this once: the late switch is T190's to settle.
- 2026-12-18T12:45Z With T190 on main, canvas.switch passed on both architectures in run 50292653961.
- 2026-12-22T00:15Z done

## Result

Closed after the board review of 2026-12-22: each item checked against main.
The drag bench presses an empty part of the title bar and fails when no frame shows the window moving (b9b31acd, with T135).
The control-sizes flake came from an icon edge read against a fixed threshold at a fractional position. The icon is now measured by coverage (e01c094f, with T173).
The late canvas switch went to T190. A one-time hang on exit was not seen again and is not filed.

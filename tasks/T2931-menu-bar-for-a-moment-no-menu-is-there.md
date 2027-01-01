---
id: T2931
title: Menu bar: for a moment no menu is there while going from one title to the next
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T02:46Z
---

## Goal

The check app-menus.slow goes from an open menu to the next title while the app does not answer. In about one run of thirty it reads the bar at an instant where neither menu is there: the first has gone and "Loading…" has not come.

Seen on 29, 30 and 31 December, on both processors, so it is older than build 85. It is not known whether a frame like that is ever drawn (a blink that a person could see) or whether only the list for screen readers is read between two changes.

## Done when

- [x] What a person sees in that moment is known, by the frames that the compositor drew
- [x] If a frame without a menu is drawn, the two menus change in one step, with a check that is red without it; else the check reads drawn frames

## Log

- 2026-12-31T20:02Z started
- 2026-12-31T20:02Z Started. Reading: a menu of the bar is a popup surface of its own. Going to the next title destroys the old popup and opens a new one, which has nothing to show until its first buffer.
  - Added a test-only order to the compositor that looks at every frame it draws, and a check on those frames (d3bf0a2756). Running it on a hosted runner, without a repair yet.
- 2026-12-31T20:51Z Seen in drawn frames, without a repair: a frame with neither menu, going to the next title while the app is not answering: 4 of 60 times on arm64, 1 of 60 on x86_64 (hosted). Going along the bar with an app that answers: 0 of 450 switches on each. So a person can see it, as a blink of one frame.
  - Separately, the list for screen readers held neither menu for a moment in 4 of 60 on x86_64, with every drawn frame having one.
  - Repair (8b1e2f4779): the compositor draws no frame between the old menu going and the new one having its picture, 50 ms at most. The check now has new popups told their size 25 ms late, so that the gap is there every time. Running it with and without the repair on both processors.
- 2026-12-31T21:40Z Red without the repair, drawn frames, hosted arm64 and x86_64: the check along the bar had bare frames in 8 of 8 runs on each, the slow one too.
  - The first repair (8b1e2f4779) was not enough: on x86_64 15 of 200 slow switches still had a bare frame, because the old menu can be gone before the new one is even asked for. Second repair (0afdc2623e): the compositor waits where the old menu says that it goes at once, as ours do for a replaced one. Running it now.
- 2026-12-31T22:12Z With the second repair, hosted arm64 and x86_64: no bare frame in 300 quick switches and 200 slow ones on each; the two checks passed 6 of 6 on each. On x86_64 one run of six failed in the Files part of the same check file (a row not found); running that part in a loop with and without the repair. Also started the kit and desktop workflows on ff772f808b.
- 2026-12-31T22:41Z The Files part in a loop: 0 of 25 failed with the repair and 0 of 25 without, on each processor, so the one failure did not come back. Clippy is clean with and without the check hooks. The desktop workflow on ff772f808b passed (run 53046234708). Waiting for the kit workflow (run 53046238051).
- 2026-12-31T22:47Z Ready for the coordinator: kit/t2931-bar-panels at ff772f808b.
  - Kit workflow (53046238051) and desktop workflow (53046234708) passed on it, both arm64. Notices pass. It merges with main without a conflict (64 commits behind, not run merged).
  - Not tried: real hardware. A screen reader can still read a moment with neither menu; only what is drawn changed.
- 2026-12-31T22:47Z assigned: kit-coordinator
- 2026-12-31T22:47Z Read by the coordinator and joined into build 88. Kit run 53046238051 and desktop run 53046234708 are green on arm64; x86_64 comes with build 88's whole run.
  - Left: the list for screen readers can hold neither menu for a moment. That is a task of its own.
- 2026-12-31T22:48Z checked: What a person sees in that moment is known, by the frames that the compositor drew
- 2026-12-31T22:48Z checked: If a frame without a menu is drawn, the two menus change in one step, with a check that is red without it; else the check reads drawn frames
- 2027-01-01T02:46Z done

## Result

On main with the 88th desktop build (ab0611d25c), green on both processors. Going along the menu bar, a menu is drawn in every frame. What a screen reader finds in that moment is T2978.

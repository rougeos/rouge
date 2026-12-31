---
id: T2931
title: Menu bar: for a moment no menu is there while going from one title to the next
status: in-progress
owner: t2931-bar-panels
area: kit
created: 2026-12-31
updated: 2026-12-31T20:51Z
---

## Goal

The check app-menus.slow goes from an open menu to the next title while the app does not answer. In about one run of thirty it reads the bar at an instant where neither menu is there: the first has gone and "Loading…" has not come.

Seen on 29, 30 and 31 December, on both processors, so it is older than build 85. It is not known whether a frame like that is ever drawn (a blink that a person could see) or whether only the list for screen readers is read between two changes.

## Done when

- [ ] What a person sees in that moment is known, by the frames that the compositor drew
- [ ] If a frame without a menu is drawn, the two menus change in one step, with a check that is red without it; else the check reads drawn frames

## Log

- 2026-12-31T20:02Z started
- 2026-12-31T20:02Z Started. Reading: a menu of the bar is a popup surface of its own. Going to the next title destroys the old popup and opens a new one, which has nothing to show until its first buffer.
  - Added a test-only order to the compositor that looks at every frame it draws, and a check on those frames (d3bf0a2756). Running it on a hosted runner, without a repair yet.
- 2026-12-31T20:51Z Seen in drawn frames, without a repair: a frame with neither menu, going to the next title while the app is not answering: 4 of 60 times on arm64, 1 of 60 on x86_64 (hosted). Going along the bar with an app that answers: 0 of 450 switches on each. So a person can see it, as a blink of one frame.
  - Separately, the list for screen readers held neither menu for a moment in 4 of 60 on x86_64, with every drawn frame having one.
  - Repair (8b1e2f4779): the compositor draws no frame between the old menu going and the new one having its picture, 50 ms at most. The check now has new popups told their size 25 ms late, so that the gap is there every time. Running it with and without the repair on both processors.

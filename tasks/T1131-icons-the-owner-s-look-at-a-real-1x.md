---
id: T1131
title: Icons: the owner's look at a real 1x screen
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T02:15Z
parent: T041
---

## Goal

The owner chose how icons are drawn on an ordinary display (T041), from pictures and a simulation: centered lines stay soft, everything else lands on whole pixels.

The owner, 2026-12-24: "let's schedule some testing on a real 1x screen at some point so that I can confirm that it's really the best approach. We can always switch to option 1 later if it turns out not to be amazing."

It needs an ordinary monitor, one whose display scale is 1. Two ways: a monitor plugged into the owner's Mac, with the canvas window on it; or the one on the test PC, when the owner is next to it.

It waits for T041's build, so that the real drawing is judged and not a simulation.

## Done when

- [ ] The page opens on a real display at scale 1, with a switch between the ways, and says in one line what to look at
- [ ] The owner has looked at 12, 14 and 16 px icons there and said which way stays

## Log

- 2026-12-24T01:43Z First thing to look at: icons larger than 16 px, which the page the owner chose from did not show. It had 16, 14 and 12 px only.
  - A line goes to a whole number of pixels, so at the controls' stroke its width changes in steps:
  - 18 px: 1.31 px today, 1 px fitted.
  - 20 px: 1.46 today, 1 fitted: lighter.
  - 22 px: 1.60 today, 2 fitted: heavier.
  - 24 px: 1.75 today, 2 fitted: heavier.
  - So icons of 20 and 22 px side by side now differ by a whole pixel in their lines, where they differed by a seventh of one.
  - Where to see it: the entry "Icon twins" has 14, 16, 20 and 24 px in one row. In what ships, the launcher has both sides: its search icon at 22 px and an app's stand-in icon at 18 px. Quick settings' tiles are at 20 px, in the prototype.
  - If the step is wrong, a limit on the size that is fitted is one line in the rule: icons past 16 px would then be drawn as today.
- 2026-12-24T02:15Z One build now shows both ways, once T041 lands: KIT_ICON_FIT is the largest size that is fitted.
  - KIT_ICON_FIT=24 fits icons of 18 to 24 px too; without it they are drawn as today.
  - KIT_ICON_FIT=0 draws every icon as before, for the comparison of 12, 14 and 16 px.
  - It is read once, when the app starts, so each way is its own start of the app.
  - The entry "Icon twins" has 14, 16, 20 and 24 px side by side. In its pictures with 24, a line is 1 px at 20 and 2 px at 24: the larger icon looks bold beside the smaller.

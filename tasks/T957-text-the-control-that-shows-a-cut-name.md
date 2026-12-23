---
id: T957
title: Text: the control that shows a cut name whole collapses a panel sized by its content
status: done
owner: t131-emoji
area: kit
created: 2026-12-23
updated: 2026-12-23T20:09Z
---

## Goal

Resting the pointer on a name that was cut shows it whole. The control that does it changes the layout around it when its parent takes its height from its content.

Found in the dock's folder panel (T780): the panel was 426 by 100 points in place of 412 high, because the control's wrapper only grows. The dock gives its items a fixed height for now.

## Done when

- [x] In a parent that takes its height or its width from its content, a text with the control around it lays out as the same text without it; a check compares the two
- [x] Table's and List's cut names look as before

## Log

- 2026-12-23T18:14Z started
- 2026-12-23T18:17Z The control now has its content's size; a check compares seven layouts with it and without it, and a hosted job tries it.
  - Cause: the control's element took a share of its parent's room (grow). A parent sized by its content has none to share, so the element had no height, and the panel was as high as its heading.
  - Change: the element takes its content's size, and gives way as a cut text does. Table and List fill their room, and now say so themselves with the classes the control had.
  - The check (cut-text-layout): one line, two lines, as wide as the content, a name that fits, a name beside a size, a grid and a list in a panel. Each must be the same picture with the control and without it. It also rests the pointer on a cut name, for the tooltip.
  - The job runs it on the old control first, where it must fail, and compares Table's and List's pictures before and after.
  - Branch kit/t957-cut-tooltip-layout at c0c1e9e86, on kit/joint-k2. No Rust is changed.
- 2026-12-23T18:24Z A trial (gh-51405005417) passed, but it does not show the dock's fault yet, so the cause logged above is not proven.
  - On the old control one layout of seven fails: a name beside a size in a row. The name was gone and the size stood alone. With the change it is right.
  - The grid and the list in a panel have their full height on the old control too. So a panel sized by its content is not enough to make the names collapse.
  - Table's and List's cut names are the same pictures before and after: 16 of 16, byte for byte.
  - The dock's panel is in a popover, which is laid out apart from the page. The check now has the two panels in a popover as well, and a new trial runs it on the old control first.
- 2026-12-23T18:28Z The dock's fault is reproduced: in a popover, a panel of names is 43 points high with the old control and 135 with the new one (trial gh-51406099216).
  - The cause, read in the renderer's source and in line with every measurement: a popover is measured against the window, and is then as high as its children's starting sizes. The control's element started at zero (grow, with no minimum).
  - A row counts its width the same way, so a name in a row had no width. A plain box asks its content for its height, so it was never affected. This corrects the cause logged first.
  - That trial still ended as failed, by the check itself: a popover is modal, so the check sees only the one opened last. It now shows them one at a time, in one place; the next trial is running (gh-51406996944).
- 2026-12-23T18:37Z The hosted trial (gh-51408042647, arm64 Linux) passed: the check fails on the old control and passes on the new one.
  - Old control: a popover of names in a list is 43 points high in place of 168, one in a grid 43 in place of 135, and the names are drawn over the page below it. A name beside a size in a row is gone.
  - New control: all nine layouts are the same picture as without it, 0 pixels differ, and the tooltip shows in the popover too.
  - Table's and List's cut names, and the window with their tooltips: 16 of 16 pictures are the same, byte for byte, before and after. The parts truncate-middle and table-in-view pass.
  - The trial before it (gh-51406996944) failed by the check: its press outside the popover fell outside the window. No fault of the popover.
  - Not covered: x86_64, macOS, and the dock's own panel, which can now lose its fixed heights.
  - Branch kit/t957-cut-tooltip-layout, on kit/joint-k2.
- 2026-12-23T18:37Z checked: In a parent that takes its height or its width from its content, a text with the control around it lays out as the same text without it; a check compares the two
- 2026-12-23T18:37Z checked: Table's and List's cut names look as before
- 2026-12-23T19:34Z The change and its check are in the base of the next joint tree (kit/base-d).
  - No work is left on my side. What remains is that tree's full run, where I read the lines of cut-text-layout, truncate-middle and table-in-view, and its landing by the coordinator.
- 2026-12-23T20:08Z done
- 2026-12-23T20:09Z In the joint tree's full run (51420238207, arm64) the check cut-text-layout passes: 11 of 11 lines, 8 seconds, the two popovers and the row among them.
  - truncate-middle (29 of 29) and table-in-view (28 of 28) pass too.

## Result

On main in 6cec5d9df: the control that shows a cut name changes nothing in the layout around it; kit run 51420238207 and desktop run 51420244117, read job by job (Linux arm64 and macOS).

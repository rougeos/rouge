---
id: T909
title: Text: at scale 1.5 the caret and the selection's highlight are one pixel apart
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T17:16Z
---

## Goal

At a display scale of 1.5 the caret and the highlight of a selection can start one screen pixel apart. At scales 1 and 2 they agree.

We ship scales between 1 and 2, so this is seen.

Found while T821 was measured on Linux: at 1.5 the caret's place along the line is off by up to a third of a point, on either side.

At that scale 38 older checks of the caret's height and of the selection's rows also fail, with and without T821's patch. They were written for scales 1 and 2. Which of them show a real fault is part of this task.

## Done when

- [ ] At scales 1.25, 1.5 and 1.75 the caret and the highlight start on the same screen pixel, in fields and text areas, light and dark
- [ ] The text field checks that were written for scales 1 and 2 also hold at 1.5, or say why a number differs there

## Log

- 2026-12-23T16:56Z started
- 2026-12-23T16:57Z Started. Read from the measurements already made at scale 1.5, before and after T821's patch; nothing new was run.
  - Along the line, the caret's middle is half a screen pixel from the highlight's edge, not one. The caret is 2 points wide, which is 3 pixels there, so its middle cannot be on a pixel's edge.
  - A worse fault, seen in the numbers and not yet in a picture: in the small and the large text areas a selection over several lines leaves one row unpainted between two lines. The regular size has none.
  - At the first line's top, the highlight starts about half a pixel lower than the caret.
  - Next: a picture of that row, and where the renderer rounds the highlight's rows.
- 2026-12-23T17:06Z Measured at 1.25, 1.5 and 1.75, with pictures (gh-51388158690): a selection over several lines shows a light stripe, one screen pixel tall, beside a blank line.
  - Large text areas at 1.25 and 1.5, small ones at 1.5 and 1.75. The regular size has none.
  - It is in the renderer: the lines' own boxes leave half a pixel between a blank line and its neighbor, and that rounds to a whole one.
  - Next: a patch that joins neighboring lines of one selection.
- 2026-12-23T17:08Z The patch and a check at 1.25, 1.5 and 1.75 are on kit/t909-selection-gap (d88ba0c83, on top of T821's branch). Not proven yet: one hosted job runs the check before and after the patch (gh-51390288406).
  - The half pixel along the line is kept: a caret of 3 pixels cannot be centered on a pixel's edge.
- 2026-12-23T17:16Z The half pixel between the caret and the highlight's edge stays, agreed with the coordinator.
  - The check's limits between whole scales are listed for its review.
  - One limit was also looser at scales 1 and 2, by mistake: it is put back in a commit that is pushed after the run in progress.

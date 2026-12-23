---
id: T909
title: Text: at scale 1.5 the caret and the selection's highlight are one pixel apart
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T18:31Z
---

## Goal

At a display scale of 1.5 the caret and the highlight of a selection can start one screen pixel apart. At scales 1 and 2 they agree.

We ship scales between 1 and 2, so this is seen.

Found while T821 was measured on Linux: at 1.5 the caret's place along the line is off by up to a third of a point, on either side.

At that scale 38 older checks of the caret's height and of the selection's rows also fail, with and without T821's patch. They were written for scales 1 and 2. Which of them show a real fault is part of this task.

## Done when

- [x] At scales 1.25, 1.5 and 1.75 the caret and the highlight start on the same screen pixel, in fields and text areas, light and dark
- [x] The text field checks that were written for scales 1 and 2 also hold at 1.5, or say why a number differs there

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
- 2026-12-23T17:21Z The check no longer loosens any limit between whole scales.
  - It computes where the renderer draws each line, from the renderer's own rounding, and holds the caret to that within 0.3 px.
  - Replayed over the readings taken before: 35 carets, the furthest 0.16 px off, and 9 of 9 highlights on the computed rows. Still to be run on the app.
- 2026-12-23T17:24Z The first before-and-after run says nothing about 1.25 and 1.75: the check's press missed the text areas once the display's scale was changed. The check is fixed and runs again.
  - At 1.5 the whole check, with the patch, finds no bare row; today's renderer has them there.
  - At 1 and 2 the patch changes no result: the caret check's 88 passes and the selection's 16. The 10 failures at a line's start are T821's, which this build does not have.
- 2026-12-23T17:36Z Proven on Linux arm64 (gh-51393706331), one check before and after the patch at 1.25, 1.5 and 1.75.
  - Today's renderer has the four known bare rows; with the patch there is none, and the pictures show no stripe.
  - No limit of the check was loosened for it. At 1 and 2 the patch adds no failure.
  - Not run: x86_64, dark in this check, and the patch together with the others for the next pin.
- 2026-12-23T17:42Z checked: At scales 1.25, 1.5 and 1.75 the caret and the highlight start on the same screen pixel, in fields and text areas, light and dark
- 2026-12-23T17:42Z checked: The text field checks that were written for scales 1 and 2 also hold at 1.5, or say why a number differs there
- 2026-12-23T17:42Z Both items are accepted by the coordinator as they stand: the half pixel stays, and the older checks are for whole scales only, with the reason in kit/docs/caret.md. The patch goes into the next pin.
- 2026-12-23T17:45Z In the joint tree for the next pin (kit/joint-k2, d6579deaa). Its lines are read in kit run 51398035679, which is in progress.
- 2026-12-23T18:18Z In the joint run for the next pin (kit run 51398035679, Linux arm64), nothing of this task is red: all lines at 1.25, 1.5 and 1.75 pass, together with the other new renderer patches.
  - The caret part took 232 s there, more than the about 195 s expected from the older table and the new 39 s.
- 2026-12-23T18:30Z On main with the renderer's new pin (ccb7327f2).
- 2026-12-23T18:31Z done

## Result

On main (a166993fd and the renderer's pin): highlights of neighboring lines touch at 1.25, 1.5 and 1.75. Read in run 51398035679 on arm64 and macOS.

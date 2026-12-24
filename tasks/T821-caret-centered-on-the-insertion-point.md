---
id: T821
title: Caret: centered on the insertion point
status: done
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T18:32Z
---

## Goal

The caret stands on the insertion point, as on the Mac.

Our caret is 2 pt wide and centered on the insertion point, as the Mac's is (measured, kit/docs/caret.md), but for two places: at the start of a line and in an empty field it stands 1 pt too far to the right, over the first letter or the placeholder's.

(Corrected on 2026-12-23: this text first said that the caret was off everywhere. The measurement in the log says where.)

Found by the emoji picker's agent on 2026-12-23.

## Done when

- [x] The caret is centered on the insertion point in every text input, on whole pixels at scales 1 and 2; at 1.5 it is 3 pixels wide and its middle is half a pixel off, the nearest there is
- [x] At the start and the end of a line it is not cut by the field's edge
- [x] kit/docs/caret.md says so; the pictures and the caret's checks hold it

## Log

- 2026-12-23T14:53Z From the emoji picker's work (T616): the same shift draws the caret over the first letter of a placeholder, in an empty focused field. Seen in 8x off-screen pictures, with and without a side padding. No task of its own: centering the caret is the fix to try first.
- 2026-12-23T15:35Z started
- 2026-12-23T15:36Z Started. Read in the renderer at our pin: the goal is only partly true.
  - Inside a line the renderer already centers a caret whose width is not its default (1.5 pt); ours is 2 pt.
  - At x = 0 (the start of a line, an empty field) it holds the caret's left edge at the text's edge, so there it stands 1 pt to the right. That fits the caret over a placeholder's first letter.
  - Read, not yet seen in pictures: that is the next step.
- 2026-12-23T15:41Z Measured in off-screen pictures on macOS, renderer at our pin, a selection's edge taken as the insertion point (scales 1, 1.5, 2; a text input, a scrolled one, a text area).
  - In the middle and at the end of a line the caret is centered already: 0.00 pt off at scales 1 and 2. At 1.5 it is 3 pixels wide, so half a device pixel off is the best there is, and it is that.
  - At the start of a line and in an empty field it stands 1.00 pt too far right, at every scale. That is the whole fault, and why it covers a placeholder's first letter.
  - So the goal's sentence, drawn from the point to the right, holds only there. The cause is one clamp in the renderer, which keeps the caret's left edge at the text's edge even when the field has padding to its left.
  - Next: let it hang into the padding, as a small patch of our fork.
- 2026-12-23T15:43Z Set aside for T894, on the coordinator's word: it blocks T891.
  - The renderer patch is written, 7 files, 29 lines added: a centered caret may hang into the field's own padding, never past its box, and the clip of a field whose text overflows is wider by the same half for the caret alone.
  - Not compiled yet, not pushed. Next: a check of the caret's place in the picture check, then the patch on the build machine.
- 2026-12-23T15:49Z A check of the caret's place is written: the middle of the caret against the insertion point at the start, inside and at the end of a line, in five fields, one of them with text longer than the field (59ca2c8a6). It is running on today's renderer, where the start should fail.
  - The patch has not been compiled: the build machine is short of space, told to the coordinator.
- 2026-12-23T15:57Z The new check on today's renderer, hosted job 51373442937, scales 1, 1.5 and 2, light and dark.
  - It fails at the start of a line in all five fields, 1.00 pt to the right each time, and nowhere else: inside and at the end it passes, half a device pixel off at 1.5 as expected.
  - At scale 1.5 the older checks of the caret's height and the selection's rows fail too, 38 of them, without any change of mine. They were written for scales 1 and 2. The caret and the highlight begin a device pixel apart there.
  - The renderer with the patch is building in one hosted job, on the coordinator's word.
- 2026-12-23T16:16Z The renderer with the patch, hosted job 51375732896: built in 168 s, and the caret is centered at every line's start.
  - 0.00 pt off at scales 1 and 2, half a device pixel at 1.5, in five fields, light and dark. Nothing moved inside or at the end of a line. The bar keeps its whole width where the text is longer than its field. Seen in the pictures too.
  - The 38 older failures at scale 1.5 are the same with and without it.
  - Four checks of the selection's shape failed with the patch, at scale 1. The highlight had not moved: the check took the caret to be drawn 1 pt to the right of the insertion point. Corrected at 70523e182; the readings of that job fit the corrected rule, but the corrected check has not been run.
  - Not measured: a right-to-left line's start.
- 2026-12-23T16:19Z Main (46d500b7d) is merged into the branch: c4a3c8cd0.
  - The patch applies as it is to the renderer that main pins now. Not compiled there; that is the joint run's.
- 2026-12-23T16:53Z Main (829a6291c) is merged into the branch: 9a8a0827b. The corrected selection check is still to be seen in the joint run.
- 2026-12-23T17:45Z In the joint tree for the next pin (kit/joint-k2, d6579deaa). Its lines are read in kit run 51398035679, which is in progress.
- 2026-12-23T18:18Z In the joint run for the next pin (kit run 51398035679, Linux arm64), nothing of this task is red: the 30 checks of the caret's place pass, at every line's start too, and so do the caret's height and the selection's shape.
- 2026-12-23T18:30Z checked: The caret is centered on the insertion point in every text input, at scale 1, 1.5 and 2, on whole pixels
- 2026-12-23T18:30Z checked: At the start and the end of a line it is not cut by the field's edge
- 2026-12-23T18:30Z checked: kit/docs/caret.md says so; the pictures and the caret's checks hold it
- 2026-12-23T18:30Z On main with the renderer's new pin (ccb7327f2). All three items hold.
  - The first item is ticked with these words, agreed with the coordinator: the caret is centered on the insertion point in every text input, on whole pixels at scales 1 and 2; at 1.5 it is 3 pixels wide and its middle is half a pixel off, the nearest there is.
  - The second: a field with no padding keeps the caret inside its box, so there it starts at the text's edge (kit/docs/caret.md).
- 2026-12-23T18:32Z done

## Result

On main (1c6ce40e8 and the renderer's pin): the caret stands centered on its insertion point. 30 of 30 checks, read in run 51398035679 on arm64.

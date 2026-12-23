---
id: T821
title: Caret: centered on the insertion point
status: in-progress
owner: t656-app-package
area: kit
created: 2026-12-23
updated: 2026-12-23T15:36Z
---

## Goal

The caret stands on the insertion point, as on the Mac.

Our caret is 2 pt wide and is drawn from the insertion point to the right, so it touches the letter after it. The Mac's is centered on the point, 1 pt to each side (measured, kit/docs/caret.md). It shows in every text field, and most at the start of a line and between two narrow letters.

Found by the emoji picker's agent on 2026-12-23.

## Done when

- [ ] The caret is centered on the insertion point in every text input, at scale 1, 1.5 and 2, on whole pixels
- [ ] At the start and the end of a line it is not cut by the field's edge
- [ ] kit/docs/caret.md says so; the pictures and the caret's checks hold it

## Log

- 2026-12-23T14:53Z From the emoji picker's work (T616): the same shift draws the caret over the first letter of a placeholder, in an empty focused field. Seen in 8x off-screen pictures, with and without a side padding. No task of its own: centering the caret is the fix to try first.
- 2026-12-23T15:35Z started
- 2026-12-23T15:36Z Started. Read in the renderer at our pin: the goal is only partly true.
  - Inside a line the renderer already centers a caret whose width is not its default (1.5 pt); ours is 2 pt.
  - At x = 0 (the start of a line, an empty field) it holds the caret's left edge at the text's edge, so there it stands 1 pt to the right. That fits the caret over a placeholder's first letter.
  - Read, not yet seen in pictures: that is the next step.

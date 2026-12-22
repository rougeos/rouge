---
id: T547
title: CrossFade: a text longer than its box is cut with an ellipsis
status: in-progress
owner: cross-fade agent
area: kit
created: 2026-12-22
updated: 2026-12-22T17:49Z
---

## Goal

Found in the header navigation round (T545, 2026-12-22): a CrossFade whose text is longer than its box draws past it instead of ending in an ellipsis.

The smallest example: a row 200 pt wide holding a CrossFade of a long title.

The round's branch carries a two-line fix (the layer may shrink; the words may shrink and have no minimum width). It lands on its own, with a check, since every header title depends on it.

## Done when

- [x] A check: a long text in a CrossFade stays inside its box and ends in an ellipsis, at rest and during a change; seen to fail without the fix
- [x] kit/docs/changes.md says what an app's author gets

## Log

- 2026-12-22T17:05Z From the header navigation round, second iteration: the fix to the layer and the words is not enough alone. CrossFade's outer box does not shrink either, so the prototype passes it className='shrink'. To settle here: whether the box shrinks by default, with the existing cross-fade checks and pictures counted for any change.
- 2026-12-22T17:13Z assigned: cross-fade agent
- 2026-12-22T17:13Z started
- 2026-12-22T17:13Z started
- 2026-12-22T17:16Z Branch kit/t547-crossfade-truncate from main. 7b82176a ([skip ci]):
  - CrossFade's box, its layer and its text shrink by default, with no class from the author (the round's fix plus the box). The text has no minimum width and ends in an ellipsis.
  - resize animated is unchanged: the box's spring now heads for the room it is given.
  - AnimatedNumber is untouched: its row is shrink-0 and is not CrossFade's.
  - An element in a CrossFade does not shrink below its own size.
  - The text gets a test id (<id>-<n>-text) for the check.
  - The check, cross-fade.truncate.*: a 200 pt row.
  - At rest: the text is cut to the row and matches a plain truncated text, picture for picture.
  - In every frame of a change to another long text, to a short one, and back: every text drawn is inside the row.
  - One batched remote job, 20261222-171602-4f7f: the build, the pictures suite, the cross-fade part, and the same part with the fix's lines removed, to see it fail.
- 2026-12-22T17:26Z Waiting on the remote machine since 17:16Z: job 20261222-171602-4f7f is queued, at place 5 of 6 in the line.
  - Meanwhile a727d9e6 ([skip ci]) adds the changes.md entry and the README row.
- 2026-12-22T17:26Z checked: kit/docs/changes.md says what an app's author gets
- 2026-12-22T17:47Z Job 20261222-171602-4f7f (7b82176a) has finished.
  - Pictures suite: exit 0, no entry failed. Not counted against main's pictures.
  - Cross-fade with the fix: 30 pass, 1 fail, truncate.longer.
  - The fail is not a text: in every frame every text drawn stays inside the 200 pt row.
  - It is the cross-fade's own box, which draws nothing: growing from the short text on its spring (spring-settle, under 1% overshoot), it passed the row by up to 1.0 pt for six frames.
  - Without the fix (the lines removed in the job): all four truncate checks fail. At rest the text is 260 pt wide in the 200 pt row, the next long one is 336 pt, and both layers are drawn past the row. That is the bug, seen to fail.
  - At rest with the fix: the text is 200 pt, and 7 of 5600 pixels differ from a plain truncated text.
  - 79ba69a1 ([skip ci]): the check now judges the texts drawn and prints the box's overshoot. It has not run since that change.
- 2026-12-22T17:47Z checked: A check: a long text in a CrossFade stays inside its box and ends in an ellipsis, at rest and during a change; seen to fail without the fix
- 2026-12-22T17:49Z Coordinator, 17:48Z: no landing on a check that no run has seen. In the confirming job:
  - A row with a fixed box after the cross-fade (a header's title and its button). If the box moves past its place in short-to-long, the spring's target gets capped and the box's bound stays 0.
  - The truncation part at 2 and 4 CPUs, ten rounds each.
  - Done in ea7aea18 ([skip ci]), the merge of main that also carries the test change, staged during the merge:
  - The row ctb: the same texts with a fixed 24 pt box (ctb-tail) at its end.
  - cross-fade.truncate.*.tail: in every frame of each change, the tail is never right of its rest and never past the row.
  - CROSS_FADE_ONLY=truncate with CROSS_FADE_ROUNDS=n runs the truncation part alone, n times.
  - Job 20261222-174935-13df, one batch: build, pictures, the cross-fade part, the truncation part at 2 and 4 CPUs (ten rounds each, pinned with taskset), then the same without the fix.

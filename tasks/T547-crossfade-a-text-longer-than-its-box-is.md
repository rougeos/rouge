---
id: T547
title: CrossFade: a text longer than its box is cut with an ellipsis
status: in-progress
owner: cross-fade agent
area: kit
created: 2026-12-22
updated: 2026-12-22T17:26Z
---

## Goal

Found in the header navigation round (T545, 2026-12-22): a CrossFade whose text is longer than its box draws past it instead of ending in an ellipsis.

The smallest example: a row 200 pt wide holding a CrossFade of a long title.

The round's branch carries a two-line fix (the layer may shrink; the words may shrink and have no minimum width). It lands on its own, with a check, since every header title depends on it.

## Done when

- [ ] A check: a long text in a CrossFade stays inside its box and ends in an ellipsis, at rest and during a change; seen to fail without the fix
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

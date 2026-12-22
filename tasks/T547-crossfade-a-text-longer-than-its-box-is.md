---
id: T547
title: CrossFade: a text longer than its box is cut with an ellipsis
status: done
owner: cross-fade agent
area: kit
created: 2026-12-22
updated: 2026-12-22T19:29Z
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
- 2026-12-22T18:01Z Confirming job 20261222-174935-13df (ea7aea18) has finished.
  - Texts inside the row, the ellipsis at rest, a long text filling the row and a short one whole: all pass in every round (the full part, then 10 rounds each at 2 and 4 CPUs).
  - The pictures suite passed. Without the fix the truncation checks fail.
  - The fixed box after the cross-fade is drawn 0.81 to 0.83 pt past the row's end in short-to-long, in all 21 rounds.
  - The cause is spring-settle's overshoot (bounce 0.15, about 0.6%), on which the box and the tail both move. The layout target is already the room.
  - The check judged the tail's leftward travel in long-to-short as past its rest; fixed in d6e45bf8.
  - Put to the coordinator: a spring of the same duration with no bounce for resize animated (a new class), or accept the overshoot and print it.
- 2026-12-22T18:01Z The confirming job found that a control after a cross-fade whose text grows back passes the row's end by 0.8 pt for a few frames, in every round. The cause is the spring itself: its small bounce overshoots by 0.63% of the distance travelled, and the control follows on the same spring.
  - Ruled by the coordinator: the curve stays, since the owner settled this motion with its bounce and a change of curve is a design round. The check holds the texts strictly inside the row in every frame, and allows the control and the box no more than the spring's own overshoot of the measured travel plus a quarter point, computed from the theme's bounce and not written by hand; the measured figure is printed. A note tells a row's author that a clipping row can cut such a control by under a point for a few frames.
- 2026-12-22T18:02Z Coordinator, 18:01Z: keep spring-settle. No new class and no change of curve: the owner settled this motion with its small bounce, and a change to it is a design round.
  - The check instead (c0b9b1c7, merged with main in 271bbd99, [skip ci]):
  - The texts drawn stay inside the row in every frame, both layers: strict.
  - The cross-fade's box, and the fixed box after it in the header's row, may pass the row's end by at most spring-settle's own overshoot of the distance travelled, plus 0.25 pt. The overshoot is read from the theme's bounce: damping ratio 1 - bounce, exp(-ratio pi / sqrt(1 - ratio^2)), 0.63% for 0.15.
  - A seeded row with the cross-fade's box kept from shrinking (shrink-0) must break that bound.
  - The README and changes.md say what a row's author does: where a row clips, give it a point of room or do not clip it.
  - Confirming job 20261222-180243-77ac: the full cross-fade part once, then the truncation part 10 rounds at 2 and 4 CPUs.
- 2026-12-22T18:23Z Confirming job 20261222-180243-77ac (271bbd99) has finished: no fail.
  - The full cross-fade part: 36 checks pass, the new ones included.
  - The truncation part, 10 rounds each at 2 and 4 CPUs, plus once in the full part (21 rounds): every truncate check passes every round.
  - The tail passes the row's end by 0.81 to 0.83 pt against a bound of 1.07 (0.63% of 130.8 pt, plus 0.25).
  - The box passes it by 0.95 to 0.97 pt against 1.22 (154.8 pt of travel).
  - The seeded row (box shrink-0) passes it by 160.28 pt against 0.73, so it fails as it must, every round.
  - At rest the ellipsis matches a plain truncated text: 7 of 5600 pixels differ, every round.
- 2026-12-22T18:25Z Workflow run 51135438241, on the coordinator's word, at ae513af9 ([x86_64-now]): a merge of main, so the lock matches main's. The diff against main is 5 files under kit/: the component, the test app, the check, the README and changes.md.
- 2026-12-22T18:32Z Its run was cancelled while it waited in the queue (about 20 jobs at once for the whole repository, eight runs waiting). It is checked with three other landings in one run on a combined branch (kit/train-1222a, run 51137026675), which the coordinator reads and lands from.
- 2026-12-22T18:32Z Coordinator, 18:32Z: run 51135438241 was cancelled. The branch's head ae513af9 rides one run with three other landings, on kit/train-1222a (run 51137026675, both architectures), which the coordinator reads and lands from. Nothing more is pushed to this branch unless the coordinator is told first.
- 2026-12-22T19:09Z Landed on main as dd4a38a6 from the combined run: nine cross-fade.truncate lines pass on each architecture, the two seeded ones among them; no picture of the 808 changed.
- 2026-12-22T19:09Z Landed by the coordinator as dd4a38a6, from the combined run 51137026675; main's run is 51144959754. The agent's scratch files (logs and shots under its worktree's build folder, 229 MB) are removed.
- 2026-12-22T19:29Z done

## Result

A text longer than its box in a CrossFade ends in an ellipsis, with no class from its author; the resize spring is unchanged.

On main as dd4a38a6. Read by the coordinator in the combined run 51137026675 and in main's run 51144959754: nine cross-fade.truncate lines pass on each architecture, the two seeded ones among them; none of the 808 pictures changed.

The check judges the texts drawn and bounds the box by the spring's own overshoot, read from the theme.

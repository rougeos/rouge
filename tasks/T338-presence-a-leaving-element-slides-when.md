---
id: T338
title: Presence: a leaving element slides when its parent lays out again during its fade
status: in-progress
owner: t291-motion-round
area: kit
created: 2026-12-21
updated: 2026-12-23T20:41Z
---

## Goal

Seen in the lock screen's round (2026-12-21): an element that leaves with a fade is drawn where it stood inside its parent. If the parent lays out again because of that removal (a row as wide as its content, centered in a column, shrinks and centers again), the leaving element slides with it while it fades. The owner saw 'Signed in' slide to the right as it faded; the round worked around it by making the row full width.

A leaving element stays where it was on screen while it fades, whatever its parent does. CrossFade with an instant resize in a centered parent may show the same.

## Done when

- [x] Reproduced in a small entry: a centered row losing a child that fades out; and CrossFade with resize instant in a centered parent
- [ ] The cause and the fix (in the framework's presence handling, or a renderer change through the fork), with a behaviour check that reads the leaving element's place over the frames of its fade
- [ ] The lock screen's workaround removed if the fix makes it unneeded

## Log

- 2026-12-22T04:58Z assigned: unassigned
- 2026-12-23T19:12Z assigned: t291-motion-round
- 2026-12-23T19:13Z started
- 2026-12-23T19:19Z A check of where a leaving element is drawn, frame by frame, is written and pushed (kit/t338-leaving-place, c0f5a5dda; part leaving-place): nine small boxes in the middle of a wider one, each losing something that fades. It runs now on the desktop's joint tree as it is, where it should fail.
  - From reading the renderer: what leaves stays a child of its box and is drawn at the box's start plus its last place in it, so it goes wherever the box goes. That is not what I had written in T760's log, which is about what is drawn over what.
- 2026-12-23T19:24Z The coordinator's word on what the repair may change (2026-12-23T19:24Z): now playing as the owner saw it in T313 is not changed by a repair on the quiet.
  - First a list of every place that moves, with figures; what the owner has judged keeps today's look, or stays out, until they have seen it.
- 2026-12-23T19:32Z Reproduced on the desktop's joint tree (gh-51417216553), twice over: in all seven cases where a box is centered again, what leaves is drawn off its place in every frame of its fade, by exactly what its box moved.
  - A row that loses its second word: 43 points to the side from the first frame. CrossFade with an instant resize, in a centered parent: 44 points. A box that moves twice: 43 one way, then 13 the other.
  - So it does not slide, it jumps at once and fades there. The eye reads that as a slide.
  - A repair is written as a proposed renderer patch (leaving-keeps-its-place, against ebdc7cf0). It is being compiled and checked, with a list of every place it moves in the designs we have checks for.
- 2026-12-23T20:07Z The repair was built and played (job gh-51419770027, arm64, head 32cfbb4a7): all 8 leaving-place checks pass in 3 of 3 plays, what leaves is at its place in every frame.
  - The 13 other parts that hold something that leaves: 750 checks passed, none failed.
  - The same job listed everything the repair moves. Two of those were wrong, and the rule is narrower now:
  - a box pushed by a line above it that gets taller (the motion page) was held; it carries what leaves it again,
  - and a box on its way on a spring was taken for one that jumped when something else changed (the bar's title, 2 to 3 points).
  - Next: the same job again with both cases in the check, and with the accepted now playing title (T313) played, for its figures.
- 2026-12-23T20:37Z checked: Reproduced in a small entry: a centered row losing a child that fades out; and CrossFade with resize instant in a centered parent
- 2026-12-23T20:37Z The narrower repair is proven (job gh-51426779602, hosted arm64, head 7734e328b): 10 of 10 leaving-place checks in 3 of 3 plays, and 754 checks in the 14 other parts, none failed, none unjudged. kit/t338-leaving-place is at 032108e6d, which adds notes only.
  - What is seen to change in the designs that have checks:
  - Now playing as accepted in T313 (one cross-fade of title and artist): the old text stays where it stood. Today it jumps by 7 to 18 points at the first frame of its fade (14.6, 10.5, 18.5 and 6.6 on the four track changes).
  - Now playing as one system with the overlays (T194): nothing moves. The 2 to 3 points of the first version are gone.
  - The lock screen's line under the field: held by the renderer in place of the fixed width.
  - Not run: x86_64 and macOS. The second and third 'Done when' stay open until the patch is in the pin and the branch is on main.
- 2026-12-23T20:41Z The coordinator's word (2026-12-23T20:40Z): the owner sees the changed title in now playing before this lands.
  - The branch has main and the fifth joint tree, and the renderer's pin with the patch (9d987067); head 46b143c1f. One run on arm64, x86_64 and macOS is started.
  - The preview is not on this task yet: a branch's macOS run keeps no native module, and a preview takes only one that main's workflow made. Opening it would compile on the Mac.
  - Waiting for the coordinator's choice of how to show it.

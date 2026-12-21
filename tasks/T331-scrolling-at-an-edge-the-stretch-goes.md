---
id: T331
title: Scrolling: at an edge the stretch goes farther than a native Mac list's
status: in-progress
owner: scroll edge agent
area: kit
created: 2026-12-21
updated: 2026-12-21T10:41Z
---

## Goal

The owner, 2026-12-21:

"I think out bounce scrolling, when at an edge, still allows us to go way farther than macOS."

Our scrolling is meant to be a native Mac list's (D62; kit/docs/scrolling.md), and the fixtures say the stretch under the fingers matches. The owner's hands say it does not, somewhere.

Find where: from the recordings of the owner's own gestures in the canvas (the gesture recorder has been on all day), which views and which kind of arrival at an edge go deeper than a native list would for the same input (a pull while at the edge; a flick whose glide reaches the edge; a view whose content fits and bounces all the same; a view that pans both ways; a second pull before the return has ended), and by how much.

Then make it match, and add the case to the fixtures so it stays matched.

## Done when

- [ ] From the owner's recordings: each arrival at an edge, its deepest stretch against what a native list gives for the same input, by kind of arrival and by view; the cases where ours is deeper named, with numbers
- [ ] The cause of each (the stretch's formula, the glide's speed carried into the edge, the return's start, a view's length used for the limit, an axis)
- [ ] The fix, with a fixture for each case that fails before and passes after, against the native list's recording
- [ ] A switch in the canvas entry 'Glide and stretch' to compare before and after; the owner has tried it

## Log

- 2026-12-21T10:41Z started

---
id: T390
title: Shell surfaces: a reserving piece declares its thickness, and its space is reserved at its first commit
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:28Z
---

## Goal

A shell surface that reserves space (the strip today, the bar and the dock later) says how thick it is, and the framework reserves that space at its first commit, before anything is drawn.

Why: on the play image's run of 2026-12-22 the session reached its 2-second bound before the strip had reserved its space. The first windows were placed on the whole screen and moved when the space arrived: a person would see windows jump at sign-in.

The cause, from the compositor agent's reading: the strip's height is fitted to its content, so the framework knows it only after the first layout, and the reservation travels with the first painted frame. On the VM that frame takes about a second of processor time (about seven times the build machine), with four processes starting at once on a cold disk.

The coordinator's design (an interface change in the framework, not the owner's decision):
- a shell surface that reserves space declares its size across its edge, as a prop;
- the framework sends the reservation on the surface's first commit;
- content taller than the declared size is clipped and said in the log;
- the rule that a window placed before the space arrived is placed again stays, as the fallback for a piece that is late anyway;
- the session's 2-second bound is not raised.

## Done when

- [ ] A reserving shell surface declares its thickness; the reservation is in the compositor at the surface's first commit, seen in a check that reads when the usable area shrank against when the first frame was presented.
- [ ] The strip uses it; its docs (kit/docs/shell-surfaces.md) and an entry in kit/docs/changes.md say so.
- [ ] On the image: the time from the session's start to the strip's reservation is printed by the graphics check, and READY no longer goes out at the bound for want of the strip.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T03:28Z started

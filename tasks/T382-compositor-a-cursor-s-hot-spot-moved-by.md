---
id: T382
title: Compositor: a cursor's hot spot moved by a buffer offset is not followed
status: in-progress
owner: compositor agent
area: kit
created: 2026-12-22
updated: 2026-12-22T02:27Z
---

## Goal

A client may move its cursor's hot spot by attaching a buffer with an offset (wl_surface.offset, or the older attach offsets). Our compositor does not fold that offset into the cursor's hot spot.

So such a client's cursor is drawn shifted when drawn as sent, and compared against its old hot spot by the recognition of T106.

Found while answering the outside reading of T106 (2026-12-22); the same gap exists without the recognition.

Fix: on a cursor surface's commit, fold the offset's delta into the hot spot, for drawing as sent and for recognition alike.

## Done when

- [x] A check, first seen failing: a client that moves its hot spot by a buffer offset has its cursor drawn where it asked, and is recognized at the new hot spot
- [ ] Landed on main on a green compositor run

## Log

- 2026-12-22T02:23Z assigned: compositor agent
- 2026-12-22T02:23Z started
- 2026-12-22T02:23Z Started by the compositor agent on branch kit/t382-cursor-offset, after cursor recognition landed. Its plan: a cursor surface's buffer offset is folded into its hot spot at commit, in the cursor's own file, with one call added to the commit handler; nothing of window placement is touched. It lands after the touchpad settings and the rounded corners, and merges them.
- 2026-12-22T02:27Z started
- 2026-12-22T02:27Z Fixed on kit/t382-cursor-offset a9ddecab. On each commit of a cursor-role surface, its buffer offset is folded into the hot spot, saturating. One call is added in state.rs's commit (the scale agent was told first); the function is in cursor.rs.
  - Seen failing first, against main's compositor: a custom cursor moved by an offset was still drawn at its old place; a theme picture whose hot spot an offset moves back was not recognized. With a plain subtraction, offsets at the integer's ends made the compositor panic.
  - All pass now on pixman and gles at 1, 1.5 and 2. Clippy is clean; 41 unit tests pass.
  - Pushed; the desktop run has started.
- 2026-12-22T02:27Z checked: A check, first seen failing: a client that moves its hot spot by a buffer offset has its cursor drawn where it asked, and is recognized at the new hot spot

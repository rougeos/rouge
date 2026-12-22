---
id: T382
title: Compositor: a cursor's hot spot moved by a buffer offset is not followed
status: done
owner: compositor agent
area: kit
created: 2026-12-22
updated: 2026-12-22T03:18Z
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
- 2026-12-22T02:37Z Desktop run 50954022530 green on a9ddecab (four parts). Waiting for the coordinator's word to merge main after the corners and push the run it lands on.
- 2026-12-22T02:37Z Built and green on its own four-part run (a9ddecab on kit/t382-cursor-offset, run 50954022530). On each commit of a cursor surface its buffer offset is folded into the hot spot, saturating. Three checks, each seen failing first, at 1, 1.5 and 2 on both renderers: a custom cursor moved by an offset is drawn where it asked; a theme picture set off by two points and moved back by an offset is recognized; offsets at the integer's ends do not stop the compositor. It waits for the rounded corners to land, merges them, and takes one more run.
- 2026-12-22T02:44Z Answered the coordinator: main cannot be made to panic through a cursor's hot spot or offset. Tested against main's compositor, built from a clean checkout at 9766ae23: hot spots at the integer's ends plus offsets left it alive and drawing.
  - A check line holding that is committed as 0da146b8, not pushed; it waits for the merge after the corners.
- 2026-12-22T02:44Z Asked by the coordinator whether a program can make the compositor on main panic through a cursor's hot spot or offset: no. Shown by the agent on main's compositor built from a clean checkout: set_cursor with hot spots at the integer's ends, on a theme picture and on a custom cursor, with offsets after each and offsets at the ends; main stayed alive and kept drawing. The panic the agent met was in its own first, non-saturating version, made to see the check fail. A check line for it is added to the branch.
- 2026-12-22T03:16Z Merged main (holds 439a132f) and pushed dada7e57. Four-part desktop run 50960114037 is green; reported to the coordinator for landing.
- 2026-12-22T03:18Z done

## Result

On main (c4222a49, from kit/t382-cursor-offset at dada7e57).

A cursor surface's buffer offset is folded into its hot spot at each commit, saturating, for cursors drawn as sent and for the recognition alike.

Read by the coordinator: the four-part compositor run on the merged head, green on every part. The checks were each seen to fail first, at 1, 1.5 and 2 on both renderers. Main was shown not to panic on hot spots or offsets at the integer's ends before the change either.

Not seen on an image yet: it comes with the next pin, with the cursor recognition's look (T106).

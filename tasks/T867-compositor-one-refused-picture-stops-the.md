---
id: T867
title: Compositor: one refused picture stops the painted frames of every window
status: done
owner: t622-window-edge
area: kit
created: 2026-12-23
updated: 2026-12-23T16:32Z
---

## Goal

One picture that the frame painter refuses, or paints too late, must not take the painted frames away from every window.

Today, while a new set of pictures is being collected, one refusal, one question older than 5 seconds or no room gives the whole set up. Nothing is asked of the painter again until the theme changes or another painter starts. What was painted stays; every new size, title or window gets the plain emergency frame. At the first sign-in on a slow start, all of them do.

Found while two outside readers looked at T812; true on main by reading, not yet shown by a run.

The repair: a picture that is refused or comes too late counts as answered for that set. Its emergency picture is drawn, it is not asked again by the same painter, and the set still comes in whole but for that one. A question that nobody wants any more is dropped.

## Done when

- [x] A check that fails on main: one refused picture while a set is collected, then a new window gets its painted frame all the same
- [x] The same for a picture that comes too late, for no room, and for the first set at sign-in
- [x] One client cannot hold all the open questions with titles that change
- [x] Green on both painters, and landed before T812

## Log

- 2026-12-23T14:29Z started
- 2026-12-23T14:33Z The checks come first, alone, on kit/t867-painter-refusal: a hosted desktop run is started on them, and it should fail.
  - What they cover: one refused picture and one late picture, each over a set shown and as the first set; every answer late; no room for one; a refused piece that leaves the screen and comes back; 120 titles that nobody answers; 42 titled windows (55 pieces).
  - Settled with the coordinator before any code:
  - A refused or late picture counts as answered for its set. A late one is still used when it comes.
  - A question nobody wants any more keeps counting until it is answered or its 5 seconds pass, and titles fill at most half of the 32.
  - Two more repairs go into this task: a redraw lost on real hardware when a set is switched during a frame's preparation, and the front window and the pointer first when there are more than 48 pieces.
- 2026-12-23T14:49Z On it again after the stop: the repair is written in three commits, main is taken in, not pushed yet
  - next: read the failing run of the checks alone for its lines and its step times, then push once and start one hosted run on that head
- 2026-12-23T14:51Z The checks fail on main's code as they should: run 51357302626, 34 lines
  - refused, late and no-room pictures, over a set shown and as the first set, on both renderers; three refusals asked twelve times; a button behind 120 titles never painted; the front window's title and the pointer unpainted with 42 windows
  - the repair is pushed in three commits, head c42718935: the refusal, the redraw on real hardware, front to back with the pointer first
  - one hosted desktop run is started on that head
- 2026-12-23T15:06Z Desktop run 51360970053 on c42718935: the repair's checks pass on both renderers but for the six of a late picture.
  - The check's own test painter was wrong there, not the repair: while it held a question it took a read with nothing for it (a buffer's deletion notice, which the client library keeps to itself) for a lost connection, and ended.
  - Repaired in 33326ce63, which also has the check say when a painter lost its connection; nothing under src/ changed.
  - Main is merged in (1ee940c35; one conflict of words in the painter's protocol text, both changes kept). Run 51364245001 on that head.
- 2026-12-23T15:19Z checked: A check that fails on main: one refused picture while a set is collected, then a new window gets its painted frame all the same
- 2026-12-23T15:19Z checked: The same for a picture that comes too late, for no room, and for the first set at sign-in
- 2026-12-23T15:19Z checked: One client cannot hold all the open questions with titles that change
- 2026-12-23T15:19Z Desktop run 51364245001 on 1ee940c35 is green: 3,516 checks pass, none fails, none is unjudged, the late picture's among them on both renderers. The same checks failed on main's code in run 51357302626.
  - The coordinator has read the difference and accepted it. It lands through the joint tree, after the renderer's new version.
  - The fix of the redraw lost at a set switch shows on real hardware only: it is for the laptop's list, and no check covers it.
- 2026-12-23T15:33Z Joined with T563 and T812 on the tree with the renderer's new version: kit/corners-and-dark, aefb5cc30; its runs are kit 51369987559 and desktop 51369995958.
  - The redraw that could be lost on a real screen is cured there by main's own new order of the frame loop (T609): the reason stays as a comment.
- 2026-12-23T16:18Z On main as 8a63d4ffe, in one commit with T812, so it did not land before it as planned but with it (the coordinator's joint tree). Green on both painters: desktop run 51369995958, 3,681 pass, none failed.
- 2026-12-23T16:18Z checked: Green on both painters, and landed before T812
- 2026-12-23T16:32Z done

## Result

One refused picture no longer stops the painted frames of other windows. On main as 8a63d4ffe.

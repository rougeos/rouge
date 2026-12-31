---
id: T361
title: Compositor: windows after a change of scale (back to their place; whole pixels at a fractional scale)
status: done
owner: t2315-between-people
area: kit
created: 2026-12-21
updated: 2026-12-28T22:49Z
---

## Goal

Two things seen when the display scale is changed in a running session (the coordinator's look at the third play image, and T352's result), both of which the owner meets when comparing the two ways of scaling on the image:

- After a change to 1.5 and back to 1, the windows keep the size they were fitted to and all sit at the same corner. A window that was moved or shrunk only to fit a smaller usable area goes back to where and how large it was when the area allows it again.
- At 1.5 in the exact way, two windows side by side can overlap by one pixel: a window's place in points is not a whole number of pixels.

Not in this task: where a new window opens (the placement rule itself), and whether windows already open move when a panel that reserves space appears later; the second is a question for the owner.

## Done when

- [x] A window fitted to a smaller usable area returns to its earlier place and size when the area allows; one the person moved or resized meanwhile stays where they put it: checks written first and seen to fail on both renderers
- [x] At a fractional scale a window's place is a whole number of pixels, so two windows placed side by side meet without a gap or an overlap: a check at 1.25, 1.5 and 1.75, seen to fail first
- [x] Seen on the image at 1.5 and back, by the coordinator

## Log

- 2026-12-21T23:14Z started
- 2026-12-21T23:16Z assigned: display scale agent
- 2026-12-21T23:20Z Started on kit/t361-after-scale from main at 89fbac95.
  - Cause of the first fault, read from the code and the coordinator's look (T299, 17:02Z): at a change the compositor places a window that no longer fits at the corner but asks no size; the app shrinks itself to the new bounds; that counts as the client resizing it, so back at 1 it is treated as moved and kept where it is, at the fitted size.
  - Cause of the second: with places in whole points, at 1.5 a window can only start on pixels 3k or 3k+2, so it cannot start at a neighbour's right edge when that edge falls on 3k+1.
  - Plan (sent to the coordinator): the compositor asks the fitted size itself and keeps each window's home until the person or its client changes it; at fractional scales a window's place is kept in device pixels.
- 2026-12-21T23:20Z The scale agent's plan, read by the coordinator. Part 1 is built as proposed: at a change of scale the compositor asks a window that no longer fits for the fitted size itself and keeps its home (place, size, the area it was in); a move or resize by the person, or a size the client took on its own, drops the home.
  - Part 2 is not built now, ruled by the coordinator: a client's buffer is its length rounded and drawn 1:1 from its origin's pixel, so with places in whole points two neighbours cannot always meet at 1.5; the remedy is places held in device pixels, which changes what every hit test, drag and damage rectangle starts from. Nothing places two windows edge to edge today (no snapping, no tiling). It waits for the feature that needs it and is written down in the compositor's docs meanwhile. The task's second item is to be read as: the finding written down, with a worked example.
- 2026-12-21T23:21Z Coordinator (#973): part 1 is built as planned, in one push of its own; its checks also cover a window maximized or full screen at the change (its saved place is its home) and the usable area changing for another reason while a home is held (the home survives).
  - Part 2 is not built now: nothing places two windows edge to edge today. Instead, a short section in the compositor's docs: the arithmetic with an example at 1.5, what it would take, and that it is unbuilt on purpose.
- 2026-12-21T23:28Z Checks for part 1 written first (headless-check step scale_after; the probe's new flag within, a client that keeps within its bounds as the framework's apps do; the scale answer now reports the usable area).
  - At the head, unchanged compositor: 22 of 40 fail, on both renderers (11 each): the untouched window of a bounds-keeping client stays at the corner at the fitted size; a client that ignores its bounds is not fitted at 1.5; a moved window, a window of which only a side fits, a maximized or fullscreen window taken out at 1.5, and a window through a reserving piece that comes and goes or stays, are not back at 1.
  - The checks that a window moved or resized by the person, or resized by its client, stays as it is pass at the head too, as they should: the head never puts a window back.
  - With the change: 40 of 40 pass on both renderers, on the remote machine.
- 2026-12-21T23:47Z Pushed kit/t361-after-scale at 6c2678d9 (checks at 52d6c9ad, the change on top).
  - On the remote machine with the change: unit tests 27 passed; clippy clean; scale_after 40 of 40 on both renderers.
  - A full headless run there finished, but its output was cut by my own filter, so its verdict is not known; the desktop workflow's run is the proof.
  - Part 2 written up, not built (coordinator, #973): the proposal's 6.4, 'Two windows side by side at a fractional scale', with a worked example at 1.5; the README points there.
- 2026-12-21T23:56Z Added 2026-12-21 from the first run on real hardware (T351's log): when the usable area shrinks because a reserving surface arrives late, a window that no longer fits and that the person has not touched is fitted again once, by the same mechanism as at a change of scale. A window the person has moved or resized stays where they put it; whether those should move too stays a question for the owner.
- 2026-12-21T23:59Z Coordinator (#1030), an addition from real hardware: on an Apple Silicon laptop the strip drew its first frame 5.5 s after the start, past T351's 2 s bound, so the first windows were placed against the whole screen and the Demo window's bottom sits behind the strip.
  - Asked: when the usable area shrinks because a reserving surface arrives (or grows its zone), a window that no longer fits and that the person has not moved or resized is fitted again, once, by the same home and rule; a touched window stays; T351's READY rule unchanged.
  - It fits the home mechanism as built (told the coordinator, #1037 or so). Checks first, in session_ready (case h).
- 2026-12-22T00:13Z Desktop run 50928646638 on 6c2678d9 (part 1 and the part 2 write-up): green.
  - The addition (#1030, #1044): when the usable area changes for another reason than the scale, a window nobody moved that is no longer inside it is placed again once from its home (refit_to_usable).
  - Check first, session_ready case h, the exact case of #1040: the strip committed with no zone, READY at the bound, four windows opened, then the zone (the probe's new layer-zone). Before the change 4 of 10 fail on both renderers (the too-tall window not fitted, the overhanging one not moved in); after it 10 of 10, with session_ready, scale_after, shell, layer_first, cascade, first_place, modes, scale_review and scale_follow all passing on the remote machine.
  - Merged main (T365's two-job workflow) and pushed 6e80f3bd.
- 2026-12-22T00:28Z checked: A window fitted to a smaller usable area returns to its earlier place and size when the area allows; one the person moved or resized meanwhile stays where they put it: checks written first and seen to fail on both renderers
- 2026-12-22T00:28Z Desktop run 50932885579 on 6e80f3bd (part 1, the late-zone addition, main merged): green, both jobs (pixman, gles), 'PASS: 0 failed' in each; 25 T361 checks passed per renderer (scale_after's 20 and session_ready case h's 5).
  - Done-when item 1 checked. Item 2 is not built, by the coordinator's ruling (#973): its write-up is in the proposal's 6.4; the item's text still asks for the build and is the coordinator's to change.
  - Ready to land as one: the branch head 6e80f3bd.
- 2026-12-22T00:29Z Landed on main as a56036dd, from kit/t361-after-scale at 6e80f3bd, on desktop run 50932885579 (both jobs green; 25 checks of this task a renderer). The coordinator read the compositor's changes: each window keeps a home, is fitted from it at every change, and the home goes when the person moves or resizes it; a usable area that changes for another reason places again, once, a window nobody moved that is no longer inside it.
  - Part 2 (two windows side by side at a fractional scale) is written up in the display scale proposal, not built, as ruled.
  - Still to see: the cold start on the laptop, on the next play image.
- 2026-12-22T00:29Z Landed on main as a56036dd by the coordinator (from 6e80f3bd, run 50932885579). Nothing more from the scale agent until the laptop's cold start is seen.
- 2026-12-22T02:09Z blocked: the coordinator: the fix is on main; what is left is the coordinator's look on the booted play image (a change of scale to 1.5 and back), which comes with the image whose pins are moving now
- 2026-12-27T21:45Z blocked: On the image: it becomes a line in the image's session test (T2213).
- 2026-12-27T23:33Z checked: Seen on the image at 1.5 and back, by the coordinator
- 2026-12-27T23:33Z unblocked
- 2026-12-27T23:33Z Seen on the image at 1.5 and back: every window is at its earlier place and size again. It is a line of the base's session test from its sixteenth on.
  - The same test shows what item 2 is about: at 1.5 two of three windows begin on half a pixel (324, 208.5 and 519, 355.5), the third on whole ones (12, 54).
  - Item 2 was written up in the display scale proposal (6.4) and not built. It goes back in the queue as what is left of this task.
- 2026-12-27T23:33Z assigned: kit-coordinator
- 2026-12-28T19:19Z assigned: t2315-between-people
- 2026-12-28T19:19Z started
- 2026-12-28T19:22Z t2315-between-people: item 2 read against today's code; it is larger than it reads, told kit-coordinator before building.
  - Since T451 a drag puts windows edge to edge, 1 point apart, so the fault shows: that point is drawn as 1 pixel in one place and 2 in another.
  - Proposed: the place stays in whole points, with a rest of -1, 0 or +1 pixel beside it, set only where a window meets another; read by the scene, the hit test and the pictures of a window entering or leaving.
  - Not proposed: every place held in pixels (display-scale.md 6.4), some 70 readers in 15 files.
  - Next: the check at 1.25, 1.5 and 1.75, to be seen red on today's compositor.
- 2026-12-28T19:29Z t2315-between-people: kit-coordinator agreed (#16980), with three limits: one function sets the rest of a pixel and one gives it to all who draw or hit; it is never written down nor told to an app; no more than 300 lines without the check.
  - Written: src/meet.rs, the rest beside the place in placed.rs, and the step side_by_side.
  - The check alone, on today's compositor: gh-52368444628, running. With the change: gh-52369010238, running.
- 2026-12-28T19:42Z t2315-between-people: seen to fail first, in gh-52370401828 on 67afb82, at 1.25.
  - With no window given a rest of a pixel, two windows 0 points apart were 0, 1 or -1 pixels apart, and two 1 point apart were 1 or 2.
  - With the change they are 0 and 1 from every place, on both renderers. 582 unit tests and clippy both ways are clean (gh-52369010238).
  - The check stopped there by a fault of its own before 1.5 and 1.75; repaired, running again as gh-52371209038. The 17 steps around it run as gh-52370458852.
- 2026-12-28T20:02Z t2315-between-people: A window drawn a rest of a pixel beside its place, so that two side by side meet (branch kit/t361-try, 283 lines of the compositor with its unit tests).
  - The 17 existing steps around it (drags, sizes, scales, menus, frames, the way out) are green with it on both renderers: 1,027 lines on pixman, 846 on GLES, none failed (gh-52370458852, arm64).
  - The new step 'side by side': green at 1.25 with the change and red without it (0 points apart: -1, 0 or 1 pixels between two; 1 point apart: 1 or 2).
  - At 1.5 it stopped at a fault of its own: it held a window within 8 points of its edge, where the drag resizes. Repaired, running again.
- 2026-12-28T20:18Z t2315-between-people: The new step at 1.25, 1.5 and 1.75 on pixman (gh-52375751738, arm64): 36 of 37 lines green, 583 unit tests and clippy both ways clean. With the change taken out 34 lines are red.
  - Found by it, in the change: when two windows moved in the same frame, one could meet the other where it stood before its own rest, and a pixel was left. Each window now meets only those that have their rest; a unit test plays every mix of three windows.
  - The one red line was the check's own: at 1.5 the middle of a window's very last pixel is past its end in points, because its size is rounded up. That is so for any window today, and is written down in display-scale.md, 6.4.
  - Running: both renderers again, and six faults (gh-52377409802, gh-52377434337).
- 2026-12-28T20:40Z t2315-between-people: One commit on today's main, 3b8f38c7b on kit/t361-whole-pixels, for the 67th build. Its whole desktop run on both processor types is started.
  - The step 'side by side' (23 s): 37 of 37 lines on pixman and on GLES; with the change taken out 35 of them are red (gh-52377409802, gh-52379673908, arm64). 583 unit tests, clippy both ways clean.
  - Six faults put back, each caught by a named line:
  - the change taken out; the gap of a drag forgotten; a window's old size kept; the pointer without the rest; a window that goes without it; two that moved in one frame.
  - Two of them were not caught at first: the step now drags an edge to a size that needs another rest, and the unit test begins from one window that stood there first.
- 2026-12-28T20:41Z Kit coordinator: 3b8f38c7b read whole and accepted for the 67th, with one line to add (a press on a window's own drag region goes by the same rest of a pixel). Its whole desktop run is going.
- 2026-12-28T20:41Z t2315-between-people: Read whole by Kit's coordinator and accepted for the 67th, with one line to add (#17147): a press on a window's drag region goes by where the window is drawn too, as the pointer everywhere else does. Added as 31bf0beab, on top.
  - Running on it: the kit's own parts under this compositor (lock, sign-in, between), the unit tests, clippy both ways, and 'side by side' on both renderers (gh-52381428176). The whole desktop run goes on, on the commit under it.
- 2026-12-28T21:00Z checked: At a fractional scale a window's place is a whole number of pixels, so two windows placed side by side meet without a gap or an overlap: a check at 1.25, 1.5 and 1.75, seen to fail first
- 2026-12-28T21:00Z t2315-between-people: Item 2 is done, for the 67th build: 31bf0beab on kit/t361-whole-pixels (two commits).
  - The whole desktop run (52381197222, on 3b8f38c7b) is green on both processor types: 8 of 8 parts and 10,293 lines on each, 583 unit tests, no red line.
  - On the added line, 31bf0beab (gh-52381428176, arm64): the kit's lock 21, sign-in 32 and between 11 lines, none red; 583 unit tests, clippy both ways clean, 'side by side' 37 of 37 on both renderers.
  - Seen on hosted machines only, not on a real screen at 1.5.
- 2026-12-28T21:20Z Joined for the 66th build of the desktop, which was still open.
- 2026-12-28T22:00Z blocked: Done and on the tree of the 66th build; it waits for the landing alone.
- 2026-12-28T22:48Z unblocked
- 2026-12-28T22:49Z done

## Result

On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.

Two windows side by side meet to the pixel at 1.25, 1.5 and 1.75, and a window finds its place again after a change of scale.

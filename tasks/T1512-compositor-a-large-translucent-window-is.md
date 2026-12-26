---
id: T1512
title: Compositor: a large translucent window is dragged at the screen's full rate
status: done
owner: t1512-drag-blur
area: kit
created: 2026-12-24
updated: 2026-12-25T22:34Z
---

## Goal

A window dragged on the laptop follows the pointer at the screen's full rate, however large it is.

The owner, on the laptop, 2026-12-24, told to the Mac coordinator: "Not sure if that's related to blur, but dragging a window on [the laptop] feels slow."

It is the blur. While a window is dragged, what is behind it is blurred again for every frame, for the whole of the window, although nothing behind it changes: only the place it is read at does. With a large window on a screen at 2x that takes longer than one refresh, so every second frame is missed.

T1507 makes each of those blurs cheaper. This task makes them unnecessary: a blurred picture of more than the window's own place, made once as the drag begins, from which each frame takes its part.

## Done when

- [x] Dragging a large translucent window over a desktop where nothing else moves makes one blur for the whole drag, not one a frame: counted, with a check that fails without the change
- [x] The picture under the window is the same as a blur made for that place, within a bound the check states, at 1x, 1.5x and 2x, on both painters where it applies
- [x] With something moving behind the dragged window a frame costs no more than today
- [x] Read on the laptop with a large window: the drag keeps the screen's full rate

## Log

- 2026-12-24T22:50Z assigned: t1512-drag-blur
- 2026-12-24T22:50Z started
- 2026-12-24T22:50Z Handed to a new agent, with the design note first. The idea: what a blur looks like at a point of the screen depends on what is behind it and not on where the window is, so one picture of a wider area serves the whole drag.
- 2026-12-24T22:58Z Design note sent to the coordinator; nothing is built before the answer.
  - The idea holds: the blur's grid fixed to the output, and one wider picture kept while only the window's place changes.
  - In a model of the filter the wide picture and one made for the place differ by at most 1 level of 255 before the saturation. Today the same place differs by 6 and more, by where the window is.
  - Proposed bound: a wide picture costs at most two of today's blurs, up to the whole output.
- 2026-12-24T22:59Z The design is approved by the coordinator.
  - The blur's grid is fixed to the output, so one place has one picture however the window got there. Today it changes a little with each pixel of a drag, a shimmer that goes with this.
  - When only a window's place changes, a wider picture is made once and each frame draws its part of it. It costs at most two of today's blurs and is at most the whole screen: for a window as large as the one the owner dragged it is the whole screen.
  - Where something behind keeps changing, a video for example, everything stays as today.
- 2026-12-24T23:00Z The coordinator approved the note as written: a wide picture costs at most two blurs of the window's own; 100 and 500 ms are named choices; pixman gets the grid only.
  - First piece at bc78bf8a0: while the blur is off, the screen is drawn as usual. Hosted job gh-51682658951 runs.
- 2026-12-24T23:01Z The owner, told to the Mac coordinator on 2026-12-24 at about 23:00Z, on this and T1507: "Let me know when both are live." and "MacOS does it fine, there's no reason we can't achieve the same."
  - So the measure is a drag at the screen's full rate on the laptop. When both are in the laptop's image, the owner is told.
- 2026-12-24T23:07Z A real drag of the owner's window read on the laptop, with a virtual pointer, back and forth for ten seconds: the older build reaches about half of the screen's rate, as the owner felt it. With T1507 it is about three quarters.
  - So T1507 alone is not enough, and this task decides it.
  - Asked for next: the same drag with the blur switched off, which says what is left beside it.
- 2026-12-24T23:09Z The owner's drag read again on the laptop with the blur switched off: practically the screen's full rate, and about 4 of 10 parts of a frame's time gone. So one blur for the whole drag is the right repair; what a drag costs beside the blur fits in a refresh.
  - The same drag by a virtual pointer is kept as a script, for the reading of this piece.
- 2026-12-24T23:10Z Commit bc78bf8a0, to be taken by itself: while the blur is off, the screen is drawn as usual.
  - Job gh-51682658951, both painters: 570 checks passed, 0 failed; 357 unit tests; clippy clean.
  - With the old wait put back, exactly the line "(off, drawn)" is red on both painters.
- 2026-12-24T23:12Z The first piece is read by the coordinator and taken into the fifteenth joint tree (bc78bf8a0): while the blur is off after a failure, the screen is drawn as usual. Seen red with the old wait put back, on both painters (gh-51682658951).
- 2026-12-24T23:16Z The wide picture and the output's grid are written, with a check step of their own, material_move (commit 8f963ac1c).
  - Job gh-51684779131 builds it for the first time, runs the step on both painters, and then six faults put back one by one.
- 2026-12-24T23:27Z First job of the wide picture read (gh-51684779131): a drag of 46 frames makes 2 blurs on OpenGL ES at 1x, 1.5x and 2x; 364 unit tests and clippy clean; 609 checks passed, 5 failed.
  - Three of the five are an older fault, repaired in a8489eeea: by the output's sides the blur took in some of the opposite side.
  - Two were the check's own scene, corrected.
  - Job gh-51686288788 runs it again, with seven faults put back after a clean run.
- 2026-12-24T23:54Z Job gh-51686288788 read. Clean: 620 checks passed, 0 failed; 364 unit tests; clippy clean. Places reached by a drag and by a window put there: 0 levels of 255 apart, at 1x, 1.5x and 2x.
  - Faults put back and caught where they should be: the part taken one pixel off, never let go, no grid, no wide picture, the blur repeating at the output's sides.
  - Not caught as they should be: a change behind that is not blurred again (caught in one line of three on OpenGL ES), and a wake-up under a lock. The check was too weak there; made sharper in dfcb0fa82, and run again in job gh-51689740250.
- 2026-12-25T00:06Z Job gh-51689740250: with the sharper checks, a change behind that is not blurred again turns its three lines red; a rest that asks for frames in vain is caught too.
  - The wake-up under a lock needs a lock that is there at once: job gh-51691217124.
  - The whole desktop run is started at 913d43a8d, and the old and new builds for the laptop are handed over.
- 2026-12-25T00:32Z checked: Dragging a large translucent window over a desktop where nothing else moves makes one blur for the whole drag, not one a frame: counted, with a check that fails without the change
- 2026-12-25T00:32Z checked: The picture under the window is the same as a blur made for that place, within a bound the check states, at 1x, 1.5x and 2x, on both painters where it applies
- 2026-12-25T00:32Z checked: With something moving behind the dragged window a frame costs no more than today
- 2026-12-25T00:32Z Ready for review at db1f0425e on kit/t1512-drag-blur; not landed.
  - Whole desktop run 51691220702 at 913d43a8d: 188 of 188 steps on arm64 and on x86_64, 6108 checks passed on each, 0 failed, 364 unit tests on each; portal and touchpad green.
  - Since that run only one check line and one sentence of the README changed. Job gh-51693828228: that line passes, and is red with its fault put back. All eight faults are caught now.
  - Open: the reading on the laptop.
- 2026-12-25T02:12Z blocked: Waits on two things, both asked for in messages to kit-coordinator: the review of kit/t1512-drag-blur at db1f0425e, and the reading on the laptop with the builds handed over. Nothing is running for it, and no work is left on the branch until one of them answers.
- 2026-12-25T03:02Z checked: Read on the laptop with a large window: the drag keeps the screen's full rate
- 2026-12-25T03:02Z Read on the laptop, by its own coordinator, with the real window dragged for ten seconds by a virtual pointer, once for each build and setting.
  - The wide picture makes one blur for the whole drag, and draws as many frames as with the blur switched off, to within two. That is all this drag has to draw: at its turns the window stays on one point for a few refreshes.
  - A second after the drag the wide picture is gone and the memory is as before.
  - The first frame of a drag still misses its refresh at the machine's default setting, as it did before the change; with the drawing thread asked onto a faster core (T1513) it does not.
  - Not done: nobody looked at the screen meanwhile.
  - The branch merges into main without a conflict (tried without writing anything); that merge is not built or checked.
- 2026-12-25T03:02Z blocked: Waits on kit-coordinator's review of kit/t1512-drag-blur at db1f0425e. The laptop's reading is in; no work is left on the branch.
- 2026-12-25T05:52Z Where this piece and T1514 meet, the coordinator added one commit, 15052f94f: an app that only the wider picture of a drag holds is not taken as seen, since that part is never shown. It has no check of its own; without it an app that nobody sees would only draw more often during a drag.
- 2026-12-25T05:52Z done
- 2026-12-25T09:13Z Live on the laptop with main's own image (9ce7eb480, the fifteenth desktop build), and read there by the Mac coordinator with a repeatable ten-second drag of a large translucent window: practically the screen's full rate, one blur at the beginning of the drag, and the finer picture and the memory back a moment after its end. What is left is the owner's own look, for a jump as a drag begins or ends.
- 2026-12-25T22:34Z The check's own order of counting, which was red once on main, is repaired on main in abda2bc9a.

## Result

On main in 3662812e7 and the commits around it: a large translucent window is dragged from one wider blur, made once for the whole drag; kit run 51730465945 and desktop run 51732877608, read job by job.
Read on the laptop: one blur in a ten-second drag, and the screen's full rate, as with the blur switched off. Nobody has watched that screen for a jump as a drag begins or ends. The owner is told when the laptop's image has this build.

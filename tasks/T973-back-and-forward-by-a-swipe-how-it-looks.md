---
id: T973
title: Back and forward by a swipe: how it looks (design round)
status: in-progress
owner: t369-scroll
area: kit
created: 2026-12-23
updated: 2026-12-23T22:17Z
waiting: the owner
preview: canvas kit/t973-back-swipe: Back by a swipe: to try; Back by a swipe: the looks, held
---

## Goal

How a sideways swipe that goes back or forward looks, chosen by the owner in the canvas.

The design is written (kit/docs/proposals/back-swipe.md, T548): two fingers sideways run the same Back and Forward commands as the mouse's buttons, only when nothing under the pointer can scroll that way, and only when the fingers lift.

Three looks to compare, on a page that really goes back and forward: an arrow that comes in at the window's edge, the page following the fingers with the page before it underneath, and the page giving a little with the arrow in the gap.

## Thread

- 2026-12-23T20:11Z agent, iteration 1: Three looks for going back and forward with two fingers, behind the switch at the top.
  - Swipe sideways over the window, then over the row of cards, which scrolls instead. The sliders under the window set the distances. The second entry shows the three looks held still.
  - Only a script has made these strokes so far, on Linux and on macOS: yours are the first real fingers. The first opening builds for about three and a half minutes.
  - your turn: Which look: A, B or C? (my pick: A)
  - Does the distance feel right? The sliders change it.
  - On from the start? (my pick: yes)
- 2026-12-23T22:17Z agent: The first opening does not build for three and a half minutes any more: that build is made, and the preview opens in seconds.

## Done when

- [ ] One entry in the canvas with the three looks behind a switch, that answers two fingers on a touchpad, over an area that scrolls sideways and one that does not
- [x] Posted for the owner with the three questions of the design: the look, the distance, and whether it is on by default
- [ ] The owner's choice is in the design, and the building of it is a task

## Log

- 2026-12-23T18:43Z started
- 2026-12-23T18:49Z A first version is on kit/t973-back-swipe, two entries in the canvas under Prototypes/Back and forward. Nobody has seen it drawn yet: a hosted run is trying it.
  - One entry is to try with two fingers: the three looks behind a switch, over a window with five places and a row of cards that scrolls sideways; under it, sliders for the distances and what the last swipe was. The other shows the looks held still, halfway and where lifting counts.
  - The strokes could not be read from TSX, so the backend has a small prototype part: it decides at the first movement whether a stroke scrolls or swipes, as the design says. It is marked as a prototype and is not meant to land as it is.
- 2026-12-23T19:09Z The first pictures of the three looks, light and dark, are drawn and I have looked at them. Three things were wrong and are changed.
  - The round button of look A let the content show through in dark: it now has an opaque base.
  - Look B did not say when lifting would count, which the design asks of every look: now the page that the lift would show is the bright one, and the other is a little gray.
  - In dark, look B's two pages had no edge between them: the upper one has a thin line now.
  - The strokes themselves are not tried yet: the first two hosted runs stopped before them, on a style that does not exist and on an element the script could not find. A third run is going.
- 2026-12-23T19:18Z The strokes work in all three looks, under our compositor on Linux arm64 (a hosted trial, not a landing check): back, forward, a short slow one that must do nothing, a short quick one that counts, one taken back, Escape with the fingers down, and a press on a folder.
  - Not shown yet: that the row of cards scrolls instead of swiping. The trial's pointer was beside the row in look A, and in looks B and C it only showed that the page stayed. The next run measures where the row is before and after.
  - The next run also does the strokes inside the focused canvas, as Open Preview starts it, because its stage pans with two fingers too.
  - Look B's gray was the same as the window frame's in light, so the page seemed to be part of the frame: it is lighter now.
  - Not tried on macOS, where the owner will open it: read in the source only.
- 2026-12-23T19:26Z preview: canvas kit/t973-back-swipe: Back by a swipe: to try; Back by a swipe: the looks, held
- 2026-12-23T19:26Z checked: One entry in the canvas with the three looks behind a switch, that answers two fingers on a touchpad, over an area that scrolls sideways and one that does not
- 2026-12-23T19:26Z The prototype is ready for a first look, on kit/t973-back-swipe, and the preview is set: one entry to try, one with the looks held still.
  - Tried by a script under our compositor on Linux arm64 (hosted runs, trials and not landing checks), in the window alone and in the focused canvas as Open Preview starts it:
  - a far stroke goes back or forward, a short slow one does nothing, a short quick one counts;
  - moved back before the lift, or Escape: nothing happens;
  - over the row of cards the row scrolls and the page stays; from the row's start or end the same stroke goes back or forward, but never within the stroke that brought it there.
  - Not tried: macOS, where the owner opens it, and real fingers. The first press of Open Preview compiles our own crates there, about three and a half minutes.
  - Next: the coordinator looks at the pictures, then the iteration is posted with the three questions.
- 2026-12-23T19:27Z unchecked: One entry in the canvas with the three looks behind a switch, that answers two fingers on a touchpad, over an area that scrolls sideways and one that does not
- 2026-12-23T19:27Z The first item is open again: it asks for two fingers on a touchpad, and only a script's strokes have been tried. It is checked when the entry has answered a real touchpad.
- 2026-12-23T19:37Z The coordinator has looked at the pictures, light and dark, and wants one change before the owner sees it: in dark, look B's gray page looked lit up, so the wrong page seemed to be the bright one.
  - Changed: in dark, the page that the lift would not show keeps its black and its content is at half strength. Light is as it was. It is being drawn again.
  - Then one trial on macOS before the owner opens it: that it compiles, that the entry opens, and strokes posted as a trackpad sends them. The script for it is written; it waits for a workflow cut down to the macOS job, which two other agents are making.
  - The iteration is posted after that, with three plain questions: the look, the distance, and whether it is on from the start.
- 2026-12-23T19:43Z Look B in dark is as the coordinator asked: the page that the lift would show keeps its strength, the other is at half strength on the same black. The light picture is the same as before. On kit/t973-back-swipe (0241ee417).
  - The prototype's Rust part passes a type check for macOS, made on a Linux runner. It links and runs nothing, so whether it works there is still open.
  - The macOS trial is ready on kit/t973-mac-trial (never to land) and not started: the job it uses is having its own first run, and its author says when it has passed.
- 2026-12-23T20:00Z The macOS trial's first run (51423111884) failed on the trial's own script, before any stroke: it looked for the app's socket from the wrong folder.
  - What it did show: the prototype compiles and links on macOS, and the focused canvas starts there and draws. What the canvas showed was not looked at, and no stroke was made.
  - The script is fixed. The coordinator had allowed one run, so a second one is asked for. The iteration waits for it.
- 2026-12-23T20:12Z checked: Posted for the owner with the three questions of the design: the look, the distance, and whether it is on by default
- 2026-12-23T20:12Z The macOS trial passed (run 51425674587): the prototype builds there, the focused canvas opens on it, and strokes posted as a trackpad sends them, with the system's glide after the lift, do what the design says: back, forward, short, quick, taken back, over the row of cards and at its start. A quick one goes one page, not two.
  - I looked at the picture of a stroke held on macOS: look A's arrow is at the edge as on Linux. Looks B and C were not tried there.
  - The first iteration is posted with the three questions. The next step is the owner's.
- 2026-12-23T22:17Z The native build that the preview needs is made, on the branch of T629, whose Rust is the same. The preview's own estimate is 5 seconds now, and the thread says so. It was not opened.

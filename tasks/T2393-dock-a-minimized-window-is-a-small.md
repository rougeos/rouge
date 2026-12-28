---
id: T2393
title: Dock: a minimized window is a small picture of itself
status: in-progress
owner: t2390-dock-windows
area: kit
created: 2026-12-28
updated: 2026-12-28T20:59Z
parent: T780
---

## Goal

A minimized window first shows in the dock as its app's icon with its title (T2390).

Next it is shown as a small picture of what it last showed, as on a Mac. The compositor draws it at the place that the dock names. So the dock's program never gets to see what is in a window.

The way from the window to its place in the dock (T1941) needs the same.

## Done when

- [ ] A minimized window stands in the dock as a small picture of itself, drawn by the compositor, and its content never goes to the dock's program

## Log

- 2026-12-28T19:54Z started
- 2026-12-28T19:58Z The plan is agreed with the coordinator. Nothing is built yet.
  - The compositor makes a small picture of a window as it is minimized, from the one that its fade has already. It keeps it until the window is back or closed.
  - The dock says where each belongs, with each frame of its own. The compositor draws the picture there, under the dock's own pixels. The dock's program never gets to see it.
  - At most 144 pixels a side and 64 windows: 5.3 MB in all. The renderer does not have to change.
  - Where there is no picture, the app's icon stands there as today.
  - Branch kit/t2393-window-pictures, from the joint tree of the 66th.
- 2026-12-28T20:08Z The compositor's half is written (kit/t2393-window-pictures, 9c1fe0fef8): the picture made as a window is minimized, its size in the dock's list, the protocol for its place, the drawing, unit tests and a check step.
  - Nothing of it has been built yet: the first hosted build is running (gh-52375705672).
- 2026-12-28T20:22Z The compositor's half builds: 586 unit tests and clippy clean, and minimizing 53, dock_windows 59, window_exit 91 and sandboxed 83 without a failure (gh-52376545544, aarch64).
  - Its own step got as far as the lock, on pixman: places at the commit, cut at the dock's edge, no picture for a place that lies, none on another piece's surface, under the dock's menus, and along with a dock that hides.
  - Two checks were red by a mistake of the check: a menu of the window is closed before it is minimized, so it is not in the picture. Corrected.
  - Kit's half and the dock's are written (fbde and after on kit/t2393-window-pictures) and are being built for the first time (gh job of 20:25Z).
- 2026-12-28T20:22Z Correction to the last entry: Kit's half and the dock's are at dada27e019, and their first build is gh-52378188838. The commit named there does not exist.
- 2026-12-28T20:32Z The compositor's step passes whole on pixman and on gles, 33 checks (gh-52378703758): also on the locked screen, after the dock starts again, for 64 windows of 66, and for what breaks the protocol.
  - 64 pictures hold 393 KB at scale 1, one takes 13 to 40 µs to make on pixman and 0.2 to 0.8 ms on a graphics driver in software, and all 64 make a pass 58 to 80 µs longer.
  - The running dock (gh-52378188838) builds, and shows the frame and the app's icon, but no picture yet: the place had no size, as its style did not reach it. Repaired, and running again with four faults (gh job after this entry).
- 2026-12-28T20:59Z The running dock shows the picture where it belongs, and it goes with its window (gh-52379943010, aarch64). Two things came out of its picture.
  - A light square stood round the app's icon while the bar grows: the bar paints its own background then, and the whole square of the icon's file was in front of the picture. Now what is in front has round corners of its own, close round the icon and its shadow. That is one number more for each place in the protocol.
  - Two of my checks looked at the wrong pixel: the pressed one lay under the pointer's tip, and the last of the corner's was past the picture. So the press check was red for a wrong reason, and one fault was missed. Both corrected, and running again with five faults.

---
id: T2393
title: Dock: a minimized window is a small picture of itself
status: done
owner: t2390-dock-windows
area: kit
created: 2026-12-28
updated: 2026-12-29T00:03Z
parent: T780
---

## Goal

A minimized window first shows in the dock as its app's icon with its title (T2390).

Next it is shown as a small picture of what it last showed, as on a Mac. The compositor draws it at the place that the dock names. So the dock's program never gets to see what is in a window.

The way from the window to its place in the dock (T1941) needs the same.

## Done when

- [x] A minimized window stands in the dock as a small picture of itself, drawn by the compositor, and its content never goes to the dock's program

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
- 2026-12-28T21:29Z The compositor is proven again with the round part in front, at the head before this entry (gh-52384825051, aarch64): 586 unit tests, clippy, 33 checks, and all 18 faults caught.
  - On the running dock (gh-52384425970) all five faults are caught, and one check was red for a good reason: while it is pressed, the picture vanished. The dock laid its own darkened tile over it, and in this setup the dock paints its bar itself also at rest, so the bar covered the picture.
  - Now the compositor darkens the picture itself, as strong as the dock says. Both halves are running again, with two more faults for it.
- 2026-12-28T21:56Z The running dock's picture looked at by the coordinator: it reads as the window, with the app's icon in its corner. One more is asked for with windows that are hard on it (white, dark, tall, wide).
- 2026-12-28T22:08Z The running dock is green with its pictures, and each of its five faults is caught (gh-52389417166, aarch64, 56 checks).
  - The compositor's steps are green too, with 20 faults caught (gh-52389432535). One line of the check itself was wrong there and is corrected: window_pictures 35, stuck 93, corners_review 29, no failure (gh-52393835492).
  - The branch has the joint build's c7e90c504e now, head 9461924225, and the check says that nothing is drawn while nothing changes.
  - Next: a picture of the dock with windows that are hard on it, light and dark, for the coordinator; then both processors at this head.
- 2026-12-28T22:55Z Handed in for the 67th: kit/t2393-window-pictures at 9461924225, from c7e90c504e.
  - Both processors are green at this head with the same counts: gh-52397775648 (x86_64) and gh-52399080125 (aarch64). 621 unit tests, clippy, eight steps of the compositor, the plain tests, and the running dock with 58 checks.
  - 25 faults were caught before the merge. The faults of two newer lines run now (gh-52403383849).
  - 64 pictures hold 393 KB, make a full redraw 31 to 57 µs longer, and nothing is drawn while nothing changes.
  - Not checked: a real graphics card, and a person's look at the dock while its items slide.
- 2026-12-28T23:09Z In the 67th's joint tree (kit/joint-67), whose whole runs are going; closed once it is on main.
- 2026-12-28T23:35Z Stays open past the 67th: that nothing is drawn at rest is proven for drawn frames only. A pass that wakes and finds nothing to draw was not counted; the check counts both now and is being run.
- 2026-12-28T23:52Z The check that the dock's pictures rest counted only frames drawn, not passes that find nothing to draw. It counts both now.
  - On the 67th's tree it is green, and red with a compositor that asks for a pass in every pass (gh-52410780274). The desktop itself was right.
  - The dock's part there: 65 checks green, with the new one for a press at the screen's edge and its two faults seen red (gh-52407345645).
- 2026-12-28T23:53Z At rest nothing is drawn and no pass is tried: 64 pictures in the dock, nothing changing, a second long, both renderers, arm64 without a graphics card (gh-52410780274). With a pass asked for in every pass the check is red on both. x86_64 runs it in the joint run of the 68th.
- 2026-12-29T00:03Z checked: A minimized window stands in the dock as a small picture of itself, drawn by the compositor, and its content never goes to the dock's program
- 2026-12-29T00:03Z done

## Result

On main with the sixty-seventh build (d3b0f05777). A minimized window is a small picture of itself in the dock, drawn by the compositor; its content never goes to the dock's program.

With 64 of them and nothing changing the desktop does nothing. Read without a graphics card on arm64; a real card has not been read.

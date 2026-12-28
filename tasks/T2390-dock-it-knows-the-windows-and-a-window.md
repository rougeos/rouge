---
id: T2390
title: Dock: it knows the windows, and a window can be minimized into it
status: in-progress
owner: t2390-dock-windows
area: kit
created: 2026-12-28
updated: 2026-12-28T15:59Z
parent: T780
---

## Goal

The dock's row is being tested. A press on an app that runs behind other windows brings it forward only when the app answers for itself, and no window can be minimized yet.

These are the pieces 3 and 5 of the nine in T780: the compositor tells the dock which windows there are, and windows can be minimized, at first with a plain fade.

The animation of minimizing is a design of its own, with the owner (T1941), and comes after it.

## Done when

- [ ] The dock knows each app's windows from the compositor, on its own feed and no other piece's, and both outside readings of it are received and judged
- [ ] A press on a running app brings its window forward, whoever made the app
- [ ] A window can be minimized by its button and by Command-M, goes to the end of the dock as its app's icon with its title, and comes back by a press there, with its place, size and desktop as before
- [ ] The minimize button is live only while a dock runs, so that no window can be lost

## Log

- 2026-12-28T13:51Z started
- 2026-12-28T13:55Z The page before code is with the coordinator and with t061-frost: what the dock is told of the windows, the one word it may say back, and how a minimized window is held.
  - Open in it: whether piece 5 lands with the app's icon at the dock's end, and the window's own picture right after (piece 6 of T780), drawn by the compositor so that no window's content goes to the shell.
  - Piece 3 begins now.
- 2026-12-28T14:03Z Piece 3 is written: the compositor tells the dock alone of the windows and brings one at a press; the dock's press and menu use it. Plain tests and types pass on the Mac. The first hosted job (build, unit tests, the new step) runs.
- 2026-12-28T14:19Z Piece 3 (the dock knows the windows): the compositor's step has 42 lines green on both renderers, and each of its 21 was seen red with its fault put back (hosted job gh-52311690804).
  - A unit test of the feed did not compile with the new field: repaired in ab766cddd, its run is under way.
  - Piece 5 (minimizing) is written, c01a216eb, and has not been compiled yet.
- 2026-12-28T14:38Z Piece 3: both outside readings received and judged. Repaired on kit/t2390-dock-windows-3 (8b7715d2a): one rule for how often the dock is told of the windows, and the switcher's guards for one that is brought. Its step has a line for each; the run is under way, nothing of it proven yet.
- 2026-12-28T15:20Z Piece 3 is ready to join (0f5bfe598 on kit/t2390-dock-windows-63, on the 63rd's ground).
  - Its step 58 of 58 on both painters, 560 unit tests, clippy, and the real dock's part 39 of 39 (gh-52321149900, gh-52323496711).
  - Faults: 33 of 35 seen red. Two did not reach their line; the step is made sharper for them and runs again.
- 2026-12-28T15:28Z Piece 3 is in the 63rd joint build. Its last two faults are seen red too (gh-52324635309 on 7699ba0de), so each fault put back was caught; that sharper step comes with piece 5.
  - Piece 5, minimizing: its step runs to about a third. One line expected what no button of a frame does (a press brings the window forward first), and is put right. The next one is being looked into.
- 2026-12-28T15:59Z Piece 3 is on main (0076a2596).
  - Piece 5, minimizing, stands on the 63rd's ground: kit/t2390-minimize. The real dock's part passes with it, 42 of 42, and its 8 faults are caught (gh-52327367384).
  - Its own step is running with 30 faults put back in turn, and the pictures of a window on its way are being taken.
- 2026-12-28T15:59Z Kit coordinator: on main with the 63rd build (0076a2596). Whole runs of kit and of the compositor green on arm64 but for one known line of a check (T2396); x86_64 runs on main now.

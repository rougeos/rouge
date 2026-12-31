---
id: T2754
title: Files behaves like any app: Quit closes its windows, and the dock shows no dot without one
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T02:20Z
---

## Goal

The owner, 2026-12-29, using the M1 laptop (image 28): "For Files: We shouldn't reproduce the weird macOS behavior. Even if technically the app will never close, it should behave like a regular app: CMD+Q closes all closable windows, and app icon doesn't show dot when no windows are open."

This changes one point of D225, by which Files has no Quit. Its program still stays ready in the background, so that a window opens at once.

## Done when

- [ ] Command-Q in Files, and Quit in its menu and in the dock, close all its windows that can be closed; one that has a question asks it
- [ ] With no window open the dock shows no mark for Files, the switcher and the menus do not list it, and a press on its icon opens a window at once
- [ ] Tried on an image

## Log

- 2026-12-30T07:24Z started
- 2026-12-30T07:24Z Branch kit/t2754-files-quit. In an app that declares kit.runsWithoutWindow, the Quit command now closes its windows and the program stays; the dock shows it as not running while it has none. Targeted hosted checks next.
- 2026-12-30T07:28Z Helper tests pass on a hosted runner and fail with the new mark taken out (gh-52702869549); the dock's new test fails without the dock change. Second commit on the branch: the sending side of T2760 (the dock's Open Folder asks for a new window).
- 2026-12-30T09:10Z Taking over the piece. The red jobs on the branch were proof runs with a fault put in, red as meant. One gap found: Command-Q did nothing in Files, whose shortcut table has no Quit. The framework now gives that key, by the declaration, to an app that runs without a window.
- 2026-12-30T09:32Z Checked on a hosted runner (gh-52720126328, head e93133d028): the types check and the whole lifetime part pass, Command-Q closes the window and the program stays, and that check fails with the new key taken out. The dock's and the open request's checks passed earlier (gh-52703259031). Not yet tried on an image.
- 2026-12-30T09:45Z Head 1e07ae92b3 on kit/t2754-files-quit, ready for build 81. The types, the commands' and the framework's tests, the lifetime part and the windows part pass on a hosted runner (gh-52722112763). Command-Q is not given in a file window shown over another program's window. Still to do: try it on an image.
- 2026-12-30T09:46Z Read by the coordinator at 1e07ae92b3: right. In Build 81, with the decision recorded (D485).
  - Command-Q closes Files' windows and the process stays; with no window there is no dot.
  - Not yet tried on an installed system: Quit in the menu bar and in the dock, a press on the icon with no window, and a restart.
- 2026-12-30T15:33Z What is built of this is on main with the desktop's 81st build (c0b80c9d85) and reaches a computer with image 33. Open until its last points are seen there.
- 2026-12-31T02:05Z Seen on a test image with image 33 (run 52882159896), by the Apps team
  - Files with no window: no dot under its icon; with one and two windows: a dot; both closed with Control-W: no dot again
  - a press on the icon with no window opens Files at Home
  - still to see on an image: Command-Q, Quit in the menu bar and in the dock, the switcher
  - the run itself is red, for a check about an unavailable folder that is not part of this
- 2026-12-31T02:20Z Seen on a test image with image 33 (run 52884300267, green), by the Apps team
  - the Quit key closes both windows of Files, its dot goes, and a press on its icon opens one window at Home, with a dot
  - still to see: Quit in the menu bar and in the dock, and the switcher

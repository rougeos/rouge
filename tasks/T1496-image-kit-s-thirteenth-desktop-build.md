---
id: T1496
title: Image: Kit's thirteenth desktop build
status: done
owner: t1335-pin
area: os
created: 2026-12-24
updated: 2026-12-25T01:26Z
parent: T1335
---

## Goal

Kit's thirteenth desktop build (981737e67) in our image, after the twelfth has landed (T1483).

What it brings: the first window of an app started from the launcher has the keyboard, a GTK app's menu stays open, and a drag shows its picture under the pointer.

## Done when

- [x] The pin and the renderer's pin are moved, and a full run is green
- [x] On the test PC a GTK app's menu opens with a plain click and stays (T1484)
- [x] On the test PC an app started from the launcher has the keyboard at once (T1396)
- [x] On the test PC windows come back after a restart as T426 says for this build

## Log

- 2026-12-24T21:05Z Held at Kit's request until a reading of the compositor's passes is done (T1390). The twelfth build's pin (T1483) goes on.
- 2026-12-24T21:17Z Free to go on: Kit's comparison shows that the slow passes are not this build's. It starts once the twelfth (T1483) is on main.
- 2026-12-24T21:18Z assigned: t1335-pin
- 2026-12-24T21:21Z Prepared on base/desktop-pin13 (on pin12's head), nothing pushed: pins at 981737e67, node-host's crate digest. own-elements check and os/tests test_*.py pass; no image built. To do before the push: merge main once pin12 is on it, add the branch to base.yml's trigger. G7's no-token reading stays right with T1396: its entry's name is not the app's id.
- 2026-12-24T22:11Z Main (a5749c683) merged in and pushed; local checks pass (own-elements, os/tests test_*.py). One full run.
- 2026-12-24T23:40Z Full run 51676033476 at 1aa0e56d0 is green: 252 tests, 246 passed, 6 recorded, none failed. Files' first frame 1.00 times main's; product images the same size as main's (a5749c683), TEST image 20 KB smaller. Image checks of what the build brings: none for T1396, T1484, T1393, T1267 or T426's windows coming back.
- 2026-12-24T23:41Z checked: The pin and the renderer's pin are moved, and a full run is green
- 2026-12-24T23:41Z The full run (51676033476) is counted and its pictures looked at by the coordinator: 245 pass, 6 recorded, none red. It is on main. What is left is the look on the test PC, with the image main's run makes.
- 2026-12-25T01:26Z Looked at on the test PC with main's lab image of ab7a8fe60, started from cold:
  - Calculator opened from the launcher by keyboard has the focus in the moment its window appears; 12*12 typed at once gives 144.
  - Its two menus open by a plain click and by F10 and are still open two seconds later.
  - An app that nobody pressed for (Chromium, started from a shell) opens behind and asks for attention.
  - Tasks, moved and made larger, comes back at the same place and size after it was closed, and after a real restart of the computer.
  - A dragged link of Chromium shows its picture at the pointer, over the page and over the desktop.
- 2026-12-25T01:26Z checked: On the test PC a GTK app's menu opens with a plain click and stays (T1484)
- 2026-12-25T01:26Z checked: On the test PC an app started from the launcher has the keyboard at once (T1396)
- 2026-12-25T01:26Z checked: On the test PC windows come back after a restart as T426 says for this build
- 2026-12-25T01:26Z done

## Result

The thirteenth desktop build is on main and was looked at on the test PC: menus, keyboard after a launch, windows back in their place, the picture of a drag. Two things found on the way are with their owners: Escape during a drag (T1393) and the windows of Files after a restart (T1490).

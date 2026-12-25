---
id: T1496
title: Image: Kit's thirteenth desktop build
status: queued
owner: t1335-pin
area: os
created: 2026-12-24
updated: 2026-12-24T23:41Z
parent: T1335
---

## Goal

Kit's thirteenth desktop build (981737e67) in our image, after the twelfth has landed (T1483).

What it brings: the first window of an app started from the launcher has the keyboard, a GTK app's menu stays open, and a drag shows its picture under the pointer.

## Done when

- [x] The pin and the renderer's pin are moved, and a full run is green
- [ ] On the test PC a GTK app's menu opens with a plain click and stays (T1484)
- [ ] On the test PC an app started from the launcher has the keyboard at once (T1396)
- [ ] On the test PC windows come back after a restart as T426 says for this build

## Log

- 2026-12-24T21:05Z Held at Kit's request until a reading of the compositor's passes is done (T1390). The twelfth build's pin (T1483) goes on.
- 2026-12-24T21:17Z Free to go on: Kit's comparison shows that the slow passes are not this build's. It starts once the twelfth (T1483) is on main.
- 2026-12-24T21:18Z assigned: t1335-pin
- 2026-12-24T21:21Z Prepared on base/desktop-pin13 (on pin12's head), nothing pushed: pins at 981737e67, node-host's crate digest. own-elements check and os/tests test_*.py pass; no image built. To do before the push: merge main once pin12 is on it, add the branch to base.yml's trigger. G7's no-token reading stays right with T1396: its entry's name is not the app's id.
- 2026-12-24T22:11Z Main (a5749c683) merged in and pushed; local checks pass (own-elements, os/tests test_*.py). One full run.
- 2026-12-24T23:40Z Full run 51676033476 at 1aa0e56d0 is green: 252 tests, 246 passed, 6 recorded, none failed. Files' first frame 1.00 times main's; product images the same size as main's (a5749c683), TEST image 20 KB smaller. Image checks of what the build brings: none for T1396, T1484, T1393, T1267 or T426's windows coming back.
- 2026-12-24T23:41Z checked: The pin and the renderer's pin are moved, and a full run is green
- 2026-12-24T23:41Z The full run (51676033476) is counted and its pictures looked at by the coordinator: 245 pass, 6 recorded, none red. It is on main. What is left is the look on the test PC, with the image main's run makes.

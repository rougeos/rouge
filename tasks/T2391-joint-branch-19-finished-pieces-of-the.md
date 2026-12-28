---
id: T2391
title: Joint branch 19: finished pieces of the base system, tested together
status: in-progress
owner: joint-18
area: os
created: 2026-12-28
updated: 2026-12-28T14:37Z
---

## Goal

Test the next finished pieces of the base system together, in one long run, and bring the desktop's next version into the image.

It holds the test that only the desktop reaches an app's menu (T2367), the program that writes our start-up keys (T2361), and Settings as an app of the image (T2387).

The desktop's version is chosen when Settings' window is on main. With it comes our own sign-in screen in the test image (T2326).

## Done when

- [x] The accepted pieces are merged, one merge each, and every local check is green
- [x] The desktop's pin is moved, with what the base has to do for it
- [ ] The test image starts to our own sign-in screen, and a person signs in there with real keys (T2326)
- [ ] A full run on the branch's head is green, and the branch is on main

## Log

- 2026-12-28T14:21Z Joined and checked on this computer: T2367, T2361, the wording of T2294, T2252's review points, T1540's round corners, T2387 (Settings), D469, and the desktop's sixty-second version with the dock.
  - Its first run has started: both images, with G3, G7, G20, G30 and DL1.
- 2026-12-28T14:26Z checked: The accepted pieces are merged, one merge each, and every local check is green
- 2026-12-28T14:26Z checked: The desktop's pin is moved, with what the base has to do for it
- 2026-12-28T14:26Z The desktop's pin is Kit's sixty-second as it lands on main (00733f960). Every check that runs on this computer passes on the pushed commit 8efc37331.
  - The first run is 52314236577: both images, with G3, G7, G20, G30 and DL1. No image has been seen yet.
  - The third point, our own sign-in screen in the test image, goes into the next joint branch: its program cannot show the people yet (T2398), and the change has a run of its own first.
- 2026-12-28T14:37Z The commit for the full run is ready on this computer, with the desktop's sixty-second merged. Its local checks pass. It is pushed when the first run has been read and that version is on main.

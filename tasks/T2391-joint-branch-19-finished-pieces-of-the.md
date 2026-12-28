---
id: T2391
title: Joint branch 19: finished pieces of the base system, tested together
status: in-progress
owner: joint-18
area: os
created: 2026-12-28
updated: 2026-12-28T13:53Z
---

## Goal

Test the next finished pieces of the base system together, in one long run, and bring the desktop's next version into the image.

It holds the test that only the desktop reaches an app's menu (T2367), the program that writes our start-up keys (T2361), and Settings as an app of the image (T2387).

The desktop's version is chosen when Settings' window is on main. With it comes our own sign-in screen in the test image (T2326).

## Done when

- [ ] The accepted pieces are merged, one merge each, and every local check is green
- [ ] The desktop's pin is moved, with what the base has to do for it
- [ ] The test image starts to our own sign-in screen, and a person signs in there with real keys (T2326)
- [ ] A full run on the branch's head is green, and the branch is on main

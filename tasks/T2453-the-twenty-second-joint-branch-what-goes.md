---
id: T2453
title: The twenty-second joint branch: what goes in, and its whole check
status: in-progress
owner: joint-22
area: os
created: 2026-12-28
updated: 2026-12-28T20:23Z
---

## Goal

Test the next finished pieces of the base system together, in one long run, and bring the desktop's sixty-fifth version into the image.

It holds the question at an app's first start (T1733), our core apps in the image (T515), commands on the computer from a dev environment (T2355) and several people signed in at once (T1940).

With them come a start entry that is whole after a power cut (T2433), a network of its own for each person's apps (T2143), the packages for typing Korean and Chinese (T2308), and a desktop that hangs and is started again (T2442).

A piece whose own run is red comes out again. Others may join before the full run.

## Done when

- [x] The accepted pieces are merged, one merge each, and every local check is green
- [x] The desktop's pin is moved, with what the base has to do for it
- [ ] Every piece that needs an image run of its own has a green one, or is out again
- [ ] A full run on the branch's head is green, and the branch is on main

## Log

- 2026-12-28T19:51Z started
- 2026-12-28T19:51Z The ten pieces are merged locally, one commit each. Three things where two pieces meet need a repair of their own before the push.
- 2026-12-28T20:20Z The tree is whole: fifteen branches merged, the desktop's new version pinned in 19 elements, and four repairs of what no single branch could show. All local checks are green on it; not pushed yet, it is being read.
- 2026-12-28T20:22Z Pushed as base/joint-22-full at 9594c1e6f2, after it was read; the full run is 52378108775.
  - All 41 source checks pass in the build machine, and every separate check on the Mac.
  - It holds thirteen branches in fifteen merges (the line before this one said fifteen branches): T2442, T1733, T2433, T515, T2355, T1940, T2308, T2143, T2305, three checks without a pipe, the desktop's sixty-fifth version with T2441, T853, and T2341 with T2409.
- 2026-12-28T20:23Z checked: The accepted pieces are merged, one merge each, and every local check is green
- 2026-12-28T20:23Z checked: The desktop's pin is moved, with what the base has to do for it

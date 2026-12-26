---
id: T1638
title: Image: the desktop's twenty-sixth build, and the icon of Files
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T14:20Z
parent: T1597
---

## Goal

The image carries the desktop's twenty-sixth build (5d3396bb5), and Files shows its own icon.

New in it for the image: the app in front asks for the fast processor cores for its two threads (T1586), the blur keeps its working pictures for each size (T1587), and the framework's command writes an app's icon beside its other files (T869).

## Done when

- [x] The full run is green on both architectures, with the tests G3, G7 and G8 read
- [x] It is on main, and the desktop's and the apps' coordinators know
- [ ] Seen on the test PC: the desktop starts, and Files has its icon

## Log

- 2026-12-26T12:28Z On base/desktop-26 with the icon's files. The local checks pass; the full run goes.
- 2026-12-26T14:18Z checked: The full run is green on both architectures, with the tests G3, G7 and G8 read
- 2026-12-26T14:18Z The full run 51947674118 is green on 4bc9cef45, 43 jobs: 261 tests pass, 6 are recorded, none fails. G3, G7 and G8 pass.
  - Its first attempt had two red parts. In one the Tasks window was missing again (T1666, the desktop's). In the other a hosted machine about four times slower than usual took 20 s for an account (T1679). Both passed when run again on the same commit.
- 2026-12-26T14:20Z checked: It is on main, and the desktop's and the apps' coordinators know

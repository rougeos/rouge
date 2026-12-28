---
id: T1638
title: Image: the desktop's twenty-sixth build, and the icon of Files
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T16:32Z
parent: T1597
---

## Goal

The image carries the desktop's twenty-sixth build (5d3396bb5), and Files shows its own icon.

New in it for the image: the app in front asks for the fast processor cores for its two threads (T1586), the blur keeps its working pictures for each size (T1587), and the framework's command writes an app's icon beside its other files (T869).

## Done when

- [x] The full run is green on both architectures, with the tests G3, G7 and G8 read
- [x] It is on main, and the desktop's and the apps' coordinators know
- [x] Seen on the test PC: the desktop starts, and Files has its icon

## Log

- 2026-12-26T12:28Z On base/desktop-26 with the icon's files. The local checks pass; the full run goes.
- 2026-12-26T14:18Z checked: The full run is green on both architectures, with the tests G3, G7 and G8 read
- 2026-12-26T14:18Z The full run 51947674118 is green on 4bc9cef45, 43 jobs: 261 tests pass, 6 are recorded, none fails. G3, G7 and G8 pass.
  - Its first attempt had two red parts. In one the Tasks window was missing again (T1666, the desktop's). In the other a hosted machine about four times slower than usual took 20 s for an account (T1679). Both passed when run again on the same commit.
- 2026-12-26T14:20Z checked: It is on main, and the desktop's and the apps' coordinators know
- 2026-12-26T16:32Z checked: Seen on the test PC: the desktop starts, and Files has its icon
- 2026-12-26T16:32Z done

## Result

The desktop's twenty-sixth build is in the image. Looked at on the test PC (main's image of e2fc3c92d): the desktop starts, and the launcher shows Files with its own icon beside the apps from Flathub.

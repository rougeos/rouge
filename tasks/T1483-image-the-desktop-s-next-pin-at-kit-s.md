---
id: T1483
title: Image: the desktop's next pin, at Kit's twelfth joint build
status: queued
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T18:45Z
parent: T1335
---

## Goal

The image takes Kit's twelfth joint build, with the eleventh inside it. From that code on a compositor on a screen starts locked, so the test and development images say at the start that it is open.

It also brings the renderer's next version and the second step of restoring windows (T426).

## Done when

- [ ] The image is built at the commit Kit landed, with all suites green
- [ ] The test and development images start with the desktop open, and an image test fails when the option for it is missing
- [ ] Apps and Kit are told, with what an app's author notices

## Log

- 2026-12-24T18:20Z base/desktop-pin12, local commits, nothing pushed: T1397 (test client presents its token, G7 judges both ways), --start open with G3's reading both ways (to be in the pin's commit), and G3 judging GTK's larger text as on, with a person's own line kept over an on and an off (T761; the on unit is on kit's kc-l, not yet on kit/joint-l0). The pin waits for the build on main.
- 2026-12-24T18:42Z started the pin at 443b9a1d7 on base/desktop-pin12
- 2026-12-24T18:45Z Pushed base/desktop-pin12 at b55d5b170 (main at ca125b66a merged in; pins at 443b9a1d7; node-host's new crate digest; --start open in the pin's commit), full run 51646520176. Local: os/tests test_*.py and own-elements check pass.
  - T426 has no image check: in the code, Files drops a window's saved row when the window is closed and gives the next one a new random id, so a closed and reopened Files window comes back as a new one (read in apps/files/src/startFiles.tsx at the pin, not run). A one-window app would need a pointer drag in G7.

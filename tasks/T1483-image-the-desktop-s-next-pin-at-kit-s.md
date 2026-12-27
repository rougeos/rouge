---
id: T1483
title: Image: the desktop's next pin, at Kit's twelfth joint build
status: done
owner: os-coordinator
area: os
created: 2026-12-24
updated: 2026-12-24T22:09Z
parent: T1335
---

## Goal

The image takes Kit's twelfth joint build, with the eleventh inside it. From that code on a compositor on a screen starts locked, so the test and development images say at the start that it is open.

It also brings the renderer's next version and the second step of restoring windows (T426).

## Done when

- [x] The image is built at the commit Kit landed, with all suites green
- [x] The test and development images start with the desktop open, and an image test fails when the option for it is missing
- [x] Apps and Kit are told, with what an app's author notices

## Log

- 2026-12-24T18:20Z base/desktop-pin12, local commits, nothing pushed: T1397 (test client presents its token, G7 judges both ways), --start open with G3's reading both ways (to be in the pin's commit), and G3 judging GTK's larger text as on, with a person's own line kept over an on and an off (T761; the on unit is on kit's kc-l, not yet on kit/joint-l0). The pin waits for the build on main.
- 2026-12-24T18:42Z started the pin at 443b9a1d7 on base/desktop-pin12
- 2026-12-24T18:45Z Pushed base/desktop-pin12 at b55d5b170 (main at ca125b66a merged in; pins at 443b9a1d7; node-host's new crate digest; --start open in the pin's commit), full run 51646520176. Local: os/tests test_*.py and own-elements check pass.
  - T426 has no image check: in the code, Files drops a window's saved row when the window is closed and gives the next one a new random id, so a closed and reopened Files window comes back as a new one (read in apps/files/src/startFiles.tsx at the pin, not run). A one-window app would need a pointer drag in G7.
- 2026-12-24T21:17Z Run 51646520176: all green but the graphics group. G3 asks the compositor for the lock's stage under a name its answer does not have; G19 finds no place kept for the named window yet. With its agent.
- 2026-12-24T21:18Z Both faults are read as the tests' own: the lock's answer is one level deeper than G3 looks, and G19 reads the file of places before its next write (at most every 2 s). The repair goes with the graphics group's word, and the merge rests on both runs.
- 2026-12-24T21:19Z The graphics failures are the tests' own (read in the run's report): G3 read ["stage"] where the answer is ["lock"]["stage"]; G19 read windows.json before the named window was in it. Fixed in one commit under os/tests, held until run 51646520176 has ended.
- 2026-12-24T21:22Z Run 51646520176: all jobs green but integrity graphics (G3, G19), CT and machine included. The tests' fix is pushed (9453df6dd, os/tests only, [integrity:graphics]).
- 2026-12-24T22:09Z Run 51669225441 (graphics only, 9453df6dd) is green: 18 passed, 1 recorded; G3, G7, G8, G19 pass. With 51646520176 for everything else, ready to merge. Files' first frame 0.99 times main's in the full run (1.01 in the graphics run); product images the same size, TEST image 0.2 MB larger.
- 2026-12-24T22:09Z Both runs read by the coordinator: 51646520176 has 237 pass, 6 recorded and the two faults of the tests; 51669225441 has 18 pass and 1 recorded, G3 and G19 among them. The pictures are right.
  - Test image 0.2 MB larger than main's; the product images are the same size. Files' first frame 0.99 times the one before.
  - Lock: open with the option, locked without it.
- 2026-12-24T22:09Z checked: The image is built at the commit Kit landed, with all suites green
- 2026-12-24T22:09Z checked: The test and development images start with the desktop open, and an image test fails when the option for it is missing
- 2026-12-24T22:09Z checked: Apps and Kit are told, with what an app's author notices
- 2026-12-24T22:09Z done

## Result

The image has Kit's twelfth joint build. The compositor on a screen starts locked now; the test and development images say that they start open, and a test fails when that is missing. The larger text of GTK apps is on. An app that uses its activation token has the keyboard as its window opens.

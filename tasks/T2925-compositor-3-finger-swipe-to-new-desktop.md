---
id: T2925
title: Compositor: 3-finger swipe to new desktop on M1 Air doesn't travel far enough to commit
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:58Z
parent: T629
---

## Goal

On the M1 Air (Image 34), a 3-finger horizontal swipe toward a new desktop starts showing the next desktop, but never travels far enough to commit/create the new desktop and snaps back.

Owner, 2026-12-31 (M1 Air on Image 34):

More M1 Air feedback: I still can't 3-finger swipe to a new desktop. It starts showing but doesn't go far enough to be created.

Inspect desktop/compositor/src/swipe.rs and how libinput GestureSwipeUpdateEvent deltas are converted to millimeters on the M1 Air trackpad (note swipe.rs:28 currently uses a placeholder DESKTOP = 60.0 mm and assumes UNITS = 1000.0 / 25.4; also check whether empty_past / reach / resisted or libinput delta scaling is limiting travel). Compare against real macOS 3-finger space-switch stroke distance/velocity and calibrate so a comfortable 3-finger swipe on the M1 Air trackpad reliably creates and switches to a new desktop.

## Done when

- [ ] Measure real libinput 3-finger swipe deltas on the M1 Air trackpad (with mac-coordinator) and check whether travel is capped by DESKTOP=60.0mm / UNITS conversion, empty_past/resisted, or commit threshold.
- [ ] Calibrate 3-finger swipe sensitivity, distance, and commit threshold to match comfortable macOS space switching (and verify both switching between existing desktops and creating a new empty desktop past the last one).
- [ ] Verified with compositor swipe checks on both architectures and confirmed on the M1 Air.

## Log

- 2026-12-31T10:15Z assigned: t2925-swipe-scale
- 2026-12-31T10:15Z Cause found. The input library gives a touchpad's movement at about a quarter of its real size, also in the form that it calls unaccelerated. Our swipe took it as the full size.
  - So half a desktop, the way after which a slow swipe goes on, took 11 cm of the fingers' travel instead of 3 cm. The laptop's trackpad is about 10 cm wide.
  - It holds for every swipe of three or four fingers, not only toward a new desktop.
  - The repair is one number, which another part of the desktop had right already. What takes the work is a check with a touchpad's own events through the real library.
- 2026-12-31T10:16Z started
- 2026-12-31T10:16Z The one number is in place and used by the swipe of three or four fingers and by the two-finger swipe at the right edge. The input library is at version 1.32.0 in our base; its source says the same as was found. Unit tests run on a hosted runner now.
- 2026-12-31T10:29Z First full run: unit tests and clippy pass on both processors. The new check ran the whole real path on a hosted runner: the software touchpad was taken as a touchpad. It stopped on a slip in the check itself, now repaired. Running again, and a second time with the old number to see it fail.
- 2026-12-31T10:57Z All checks pass on both processors, at the branch's last commit.
  - Through the real input library, on a software touchpad: 40 mm in 200 ms goes to a new desktop, which stays; 20 mm of fingers counts as 20.00 mm (4.92 with the old number, and the check fails).
  - One timing check of the several-screens step failed once and passed when run again.
  - A swipe now needs about 33 mm if the fingers stop before lifting; a short quick flick of 10 mm is enough. The distances were left as they were.
  - Only a hand on the laptop can tell whether that feels right.
- 2026-12-31T10:58Z The coordinator read the last run: green on both processors, on the second attempt; the first had one timing line red in another step. The repair goes into image 36.
  - By calculation, 30 mm of slow travel, or a flick of 10 mm, now changes the desktop.
  - Open: how it feels on the laptop, above all whether a short flick changes the desktop by accident.
- 2026-12-31T10:58Z assigned: kit-coordinator

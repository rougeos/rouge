---
id: T1781
title: Desktop: its own notices, as banners and in the column, and Do Not Disturb
status: in-progress
owner: t1781-own-notices
area: kit
created: 2026-12-26
updated: 2026-12-26T22:48Z
parent: T1599
---

## Goal

The second step of the notifications (T1599). The desktop says something itself, before any app does.

Today an app that quits by a fault is simply gone. A full disk is told by nobody. After a power cut nobody says that the last changes may be missing (T1702).

The owner approved the look on 2026-12-26 (T203), and said the same day of an app that ends by a fault: "when an app quit unexpectedly, that can be a standard notification in the notification center" (T662).

The plan is in kit/docs/proposals/notifications-and-controls.md, sections 6, 8 and 9, and the look in kit/design/notifications.md, section 15.

How long a notice is kept is the owner's question on T1599. Until it is answered it is one value in the code, a week.

An update that failed is told by nothing today, so it is not part of this.

## Done when

- [ ] The desktop's program keeps its notices in a table of its own, by rules that are tested without a screen: one of a kind at a time, one an app for faults, the oldest goes past a limit or by age, and a full disk ends nothing
- [ ] Each of the four notices comes when its cause happens: an app that quit unexpectedly (with Open Again), changes that may be missing after a power cut, little space left and almost none, the battery about to run out
- [ ] A notice shows as a banner by the approved design and stands in the column under the tiles afterwards; the critical ones stay until answered, also under Do Not Disturb
- [ ] Do Not Disturb is a tile in the Control Center, and holds after a restart
- [ ] Nothing shows while the screen is locked, and what came meanwhile is in the column after it
- [ ] Seen under our compositor with real windows, light and dark, and on the image

## Log

- 2026-12-26T20:41Z assigned: t1781-own-notices
- 2026-12-26T20:42Z started
- 2026-12-26T20:59Z Part 1 (no screen) is commit 44d540aec on kit/t1781-own-notices: rules, table, the four sources, the power service's warning, notices.session, the lock's word.
  - Local: 23 Node tests, 3 feed tests pass; each rules and store check seen red with its fault.
  - Rust, system tests and the compositor's lock line: hosted job 52006778459 running.
  - Part 2 (banners, column list, Do Not Disturb tile, behaviour part) is being written.
- 2026-12-26T21:01Z Coordinator's five points on part 1 done in code (critical banners after unlock, age only of seen notices, ids never reused, the session source, the setDb comment); 26 Node tests pass, the new ones seen red. Part 2 behaviour part and pictures: hosted job 52007961813.
- 2026-12-26T22:20Z Behaviour 49 PASS, 0 FAIL (job 52013946119, before the merge of the 33rd build); Rust and lock-line faults seen red.
  - Planted faults (52015065789) turned the behaviour checks red but four; those four checks were weak or their fault was, and are rewritten.
  - At rest, 60 s, column closed: 1 frame and 1 timer (the clock's minute), no new table result. Node PSS 325.4 MB against main's 318.4; two more helpers (units, storage).
  - Now: merged head in job 52017304015, then kit/t1781-whole.
- 2026-12-26T22:34Z Merged head clean (job 52017304015: behaviour 49/0, edge 145/0, all behaviour checks seen red). Whole runs on kit/t1781-whole at 94fa5060a: kit 52018913207, desktop 52018916004.
- 2026-12-26T22:35Z Looking for the cause of the extra wakes at rest (coordinator's ask): hosted job 52019046958 traces the desktop's program, branch and main, column closed, 30 s.
- 2026-12-26T22:48Z Whole run 52018913207: behaviour-6 (arm64) ran no check (no cargo in test jobs, part 553 built the stand-ins with it). Fixed at ee3d563ca (build job installs the three stand-ins beside the helper); trial with cargo off PATH in hosted job 52020454407. Image builds name their programs, so no stand-in ships.

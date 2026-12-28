---
id: T1781
title: Desktop: its own notices, as banners and in the column, and Do Not Disturb
status: in-progress
owner: t1781-own-notices
area: kit
created: 2026-12-26
updated: 2026-12-28T02:38Z
blocked: Built and on main. Left is one look at the notices on a published image: the base's fifteenth carries them.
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

- [x] The desktop's program keeps its notices in a table of its own, by rules that are tested without a screen: one of a kind at a time, one an app for faults, the oldest goes past a limit or by age, and a full disk ends nothing
- [x] Each of the four notices comes when its cause happens: an app that quit unexpectedly (with Open Again), changes that may be missing after a power cut, little space left and almost none, the battery about to run out
- [x] A notice shows as a banner by the approved design and stands in the column under the tiles afterwards; the critical ones stay until answered, also under Do Not Disturb
- [x] Do Not Disturb is a tile in the Control Center, and holds after a restart
- [x] Nothing shows while the screen is locked, and what came meanwhile is in the column after it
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
- 2026-12-26T22:57Z Stand-ins trial (52020454407): with cargo off PATH, notices 28 PASS 0 FAIL from target/addon; without the stand-ins one FAIL line (notices.stand-ins). Head b994e8953 has the three repairs; column and notices running on it (52021043474).
- 2026-12-26T23:01Z The wakes at rest are settled: 150 seconds each on one machine, the desktop's program with the notices and main's without. 225 and 227 switches, and in 142 and 141 of the 147 seconds in which nothing was drawn the program did not wake at all. What wakes it is the clock's minute, in both. The higher count of the first reading did not come again. Nothing to repair.
- 2026-12-26T23:02Z Head b994e8953: column and notices 49 PASS 0 FAIL (52021043474).
  - Wakes at rest (52020078639, 150 s): branch 225, main 227 context switches; 147 seconds without a picture 86 and 84. No wake a second, no poll of the database.
  - The earlier 155 v 93 in 60 s: probably how many bursts (a minute's picture, one late burst after start) fell in the window; not proven.
- 2026-12-26T23:02Z Whole runs ended: desktop 52018916004 success; kit 52018913207 failed in behaviour-6, unit and conformance (arm64), all three repaired at b994e8953; its x86_64 jobs were skipped, so not checked on x86_64. The joint tree's run is what will show it.
- 2026-12-26T23:28Z The joint tree's whole runs (52021633394, 52021631059): all green on both processor types but one line, notices.open-again-starts-the-app, red on both. The notice goes and the app's program is not seen to start within 8 seconds. Being looked at with repeats that say what was answered.
- 2026-12-26T23:48Z The one red line of the thirty-fourth's run (Open Again starts the app) was the check's fault.
  - For an app that the system ships, the system's own entry always wins. The check had put its marking entry in the person's folder, so the stand-in system's empty entry was started: started, and no mark.
  - The task's own jobs were green because their native module was built without the test hooks that the workflow has. Repaired in the thirty-fourth's tree, whole run 52027175067.
- 2026-12-27T00:45Z checked: The desktop's program keeps its notices in a table of its own, by rules that are tested without a screen: one of a kind at a time, one an app for faults, the oldest goes past a limit or by age, and a full disk ends nothing
- 2026-12-27T00:45Z checked: Each of the four notices comes when its cause happens: an app that quit unexpectedly (with Open Again), changes that may be missing after a power cut, little space left and almost none, the battery about to run out
- 2026-12-27T00:45Z checked: A notice shows as a banner by the approved design and stands in the column under the tiles afterwards; the critical ones stay until answered, also under Do Not Disturb
- 2026-12-27T00:45Z checked: Do Not Disturb is a tile in the Control Center, and holds after a restart
- 2026-12-27T00:45Z checked: Nothing shows while the screen is locked, and what came meanwhile is in the column after it
- 2026-12-27T00:45Z On main in c2607f420. Checked under our compositor on both processor types (part 553 and the pictures, run 52027175067). Left: seen on the image.
- 2026-12-28T02:38Z blocked: Built and on main. Left is one look at the notices on a published image: the base's fifteenth carries them.

---
id: T2545
title: Dock: an app that is closed normally never shows the mark of a crash
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T05:39Z
parent: T780
---

## Goal

The owner, on the test PC on 2026-12-28: closing LibreOffice Calc normally leaves its icon in the dock, with the red mark of an app that quit unexpectedly.

A normal close must never look like a crash.

## Done when

- [x] The cause is shown with the real LibreOffice, not guessed
- [ ] LibreOffice Calc and Writer, opened from the launcher, the dock and a file, and closed in every normal way, leave no mark in the dock
- [x] An app that really crashes, and one that really never opens a window, still get their mark
- [x] The same holds for other apps whose windows have another name than the app that was started

## Log

- 2026-12-29T05:05Z started
- 2026-12-29T05:05Z Trial run started (gh-52453718084): LibreOffice from Flathub under our compositor on a hosted runner, each start and end recorded (branch kit/t2545-trial, not to land).
- 2026-12-29T05:21Z Cause seen with the real app (gh-52453718084): Calc's start is the unit org.libreoffice.LibreOffice.calc, but its window is counted under the sandbox's id org.libreoffice.LibreOffice. So the start ends without a window of its own id. Repair: apps.runs says which sandbox a start's main process is in, and the desktop counts that sandbox's windows for the start. Checks running.
- 2026-12-29T05:46Z Repair on kit/t2545-calm-end, head b7875d8bc7. Checked: LibreOffice from Flathub on arm64 and x86_64 (old joining marks Calc and Writer after a normal close, new one does not); gh-52457311766: helper 21 tests, node 739, dock check 70 of 70, and 2 red with the fault put back. Not verified: File > Exit (Ctrl+Q did not close LibreOffice in the trial), files opened from Files itself, the test PC. Open: the dock shows LibreOffice's icon as running, not Calc's.
- 2026-12-29T05:48Z Read and joined into kit/joint-70. The cause: Calc starts under its own entry, and its windows count as LibreOffice's, so the end of the start read as an app that never opened.
  - Checked with the real LibreOffice on both processors: a normal close leaves no mark, a crash still does.
  - Not yet seen on the test computer.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-30T05:39Z checked: The cause is shown with the real LibreOffice, not guessed
- 2026-12-30T05:39Z checked: An app that really crashes, and one that really never opens a window, still get their mark
- 2026-12-30T05:39Z checked: The same holds for other apps whose windows have another name than the app that was started
- 2026-12-30T05:39Z Items 1, 3 and 4 are ticked: their tests pass in main's own runs. Left: LibreOffice closed in every normal way, by hand on the test computer, with File > Exit, Control-Q and a file opened from Files.

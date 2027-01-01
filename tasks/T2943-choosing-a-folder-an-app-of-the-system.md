---
id: T2943
title: Choosing a folder: an app of the system asks for one with the standard dialog
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2027-01-01T11:59Z
parent: T2726
---

## Goal

Settings lets a person choose which folders a development environment may use (T2726). The owner asked for the standard folder picker there.

The library can serve such a dialog, for Files. It cannot ask for one.

The way is the ordinary request that any app makes, for a folder. A program of the system is in no sandbox, so it gets the folder's real path, and no other app is given access to anything.

It can be built and used with a fake now. On a computer it works once the dialogs are turned on (T659, T1701). Until then the call says that no dialog can be shown.

## Done when

- [x] One call in the system's library opens the folder dialog over the asking window and gives the folder's real path, a cancel, or that no dialog can be shown
- [x] Only a program outside a sandbox gets a real path; one inside is told so, and never gets a path that a service cannot use
- [x] A window that closes, a second request and a dialog service that ends are handled, each with a check that was red before
- [x] A fake for the canvas, a page in the docs, and Apps is told
- [x] Tried once from Settings on an image that has the dialogs

## Log

- 2026-12-31T11:58Z assigned: t2943-choose-folder
- 2026-12-31T11:59Z Apps also needs to know before the first press whether a folder can be chosen, so that a button can be off from the start. Added to the work.
- 2026-12-31T11:59Z started
- 2026-12-31T11:59Z Sent the coordinator the call's names (chooseFolder, folderChooser, fakes). Now reading the portal front end 1.22.1 and the framework's bus code.
- 2026-12-31T12:13Z Call, chooser source and fakes written and pushed to kit/t2943-choose-folder (8a52a51f23). Front end 1.22.1 read: the file chooser is exported only where a service is set up, so asking its version says whether there is one. Trial build running on a hosted runner.
- 2026-12-31T12:28Z Handoff: code and tests pushed to kit/t2943-choose-folder (8a52a51f23), not yet compiled or run green; hosted trial gh-52962060975 is running. Note in build/handoff-kit/T2943.md.
- 2026-12-31T12:34Z Took over from the stopped agent: reading the first compile (hosted job gh-52962060975), then repairs, the whole kit run and the red checks.
- 2026-12-31T13:06Z First compile read: one borrow error in chooser.rs (the module never built, and a test without it left pretend portals running, so the job hit its 45 minutes). Repaired, with two faults of the test itself; core tests pass. Second targeted job running.
- 2026-12-31T13:16Z Module builds and clippy passes on the branch; system tests had one wrong expectation of the test itself, fixed. Whole kit run 52971468659 (with x86_64) started at a608ecedb2; in parallel a hosted job takes out one mechanism at a time (gh-52971464656).
- 2026-12-31T14:10Z Every mechanism of the call was taken out once and a system test went red each time (gh-52971464656). Faults found by the first run and repaired: the interface lists, the two tests of the window and of a bus with no portal. Both new parts pass on a hosted runner. Second whole run started at 9c52800729 with x86_64 at once.
- 2026-12-31T14:39Z checked: One call in the system's library opens the folder dialog over the asking window and gives the folder's real path, a cancel, or that no dialog can be shown
- 2026-12-31T14:39Z checked: Only a program outside a sandbox gets a real path; one inside is told so, and never gets a path that a service cannot use
- 2026-12-31T14:39Z checked: A window that closes, a second request and a dialog service that ends are handled, each with a check that was red before
- 2026-12-31T14:39Z checked: A fake for the canvas, a page in the docs, and Apps is told
- 2026-12-31T14:39Z Removed a second way of picking the window that no check could tell from the first (used last is noted whenever a window gets the keyboard); the other-app check now makes sure the keyboard is in the other app. Whole run restarted at the new head a30bd43ae0: 52983382127.
- 2026-12-31T15:06Z Without the window used last, the window checks go red (gh-52985859722); with it, all pass and clippy is clean. Whole run 52983903661 at 1e73e675f1 is running with x86_64 at once.
- 2026-12-31T15:06Z Read whole by the coordinator, accepted and joined into build 87 (a38b34bca1). Its own whole run 52983903661 is still going. Left: tried once from Settings on an image that has the dialogs.
- 2026-12-31T15:21Z Whole run 52983903661 read to its end, both processors. Nothing red is from this change: both new parts pass on arm64 and x86_64. Red: the Playback bar first frame (known), and Files' two files-startup checks in behaviour-7, which the base had before this branch.
- 2026-12-31T15:25Z Run 52983903661 read to its end on both processors: nothing red from this change. Each mechanism was taken out in turn and a check went red. In build 87.
  - Left: tried from Settings on an image that names the service for choosing files.
- 2026-12-31T17:05Z No agent is at work on it: the piece is finished and in build 87. Its whole kit run 52995873507 is green on arm64 and in its x86_64 half; the task is looked at again when the build lands on main.
- 2026-12-31T18:45Z No agent is at work on it: the piece is finished and in build 87 (538424b461), whose last whole runs on both processors are going (kit 53018120466, desktop 53018124087). Looked at again when the build lands on main.
- 2026-12-31T19:21Z assigned: kit-coordinator
- 2026-12-31T19:58Z On main with the desktop's 87th build (8c1d063d72), green on both processors.
  - Left: tried once from Settings on image 38.
- 2027-01-01T11:57Z Tried on the test PC with image 39: Settings, Environments, Add a Folder opens the folder dialog in front of Settings with the keyboard. The chosen folder was in the list, and Settings in front again.
- 2027-01-01T11:59Z checked: Tried once from Settings on an image that has the dialogs
- 2027-01-01T11:59Z Closed by the coordinator: seen working on the test PC with image 39 by the base system's coordinator, with the real programs.
- 2027-01-01T11:59Z done

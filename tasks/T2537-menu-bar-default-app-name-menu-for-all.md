---
id: T2537
title: Menu bar: default app-name menu for all apps and Flatpak menu spec for incompatible apps
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T09:52Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'There should be menu items when clicking the app name in the menu bar, even for apps that don't expose menu items. Also, once the format built, we'll need to let the flatpak coordinator know about how to expose menu items for incompatible apps directly in the flatpak def.'

Two deliverables:
- Clicking the focused app's name in the menu bar always opens a baseline OS-provided app menu (e.g. Hide, Hide Others, Quit) even when the app exports no DBusMenu/app menus of its own.
- Once the menu format/spec (T741) is settled, document and hand off to flatpak-coordinator how a Flatpak package definition can declare/expose menu items for incompatible third-party apps directly.

## Done when

- [ ] Clicking the app name in the menu bar opens a working default app menu (Hide / Hide Others / Quit, etc.) even for apps exposing zero menus
- [ ] Flatpak-level menu declaration format for incompatible apps is documented and handed off to flatpak-coordinator
- [ ] Verified on third-party apps without DBusMenu support

## Log

- 2026-12-29T04:43Z assigned: t2537-app-menu
- 2026-12-29T04:47Z Declared menus: read Flatpak 1.18.6's export rules. No exported folder takes a JSON file, so the design is a file under /app/share/rouge/ read from the running instance's deploy folder. Writing the design and a trial.
- 2026-12-29T04:47Z started
- 2026-12-29T04:47Z Plan: compositor hides by the minimizing way (no dock item), bar's app name becomes a menu in the app menus' row, Quit through the quit order with a new sender. Command-Q not shown: the desktop cannot know that an app answers it.
- 2026-12-29T04:51Z Pushed f8426ba093. Hosted x86_64 runs gh-52451888505 (compositor, two faults) and gh-52451912774 (bar, dock, canvas pictures, one fault).
- 2026-12-29T04:57Z Declared menus: design written (kit/docs/proposals/declared-menus.md, kit/t2537-declared 8ee25996d5). Trial gh-52452463270 (arm64, Flatpak 1.18.6): PASS 0 failed; the file is found in the deploy folder after an install, is in no exported folder, and Flatpak strips a key of ours from the desktop entry. Not sent to flatpak-coordinator yet: kit-coordinator reads it first. Nothing built.
- 2026-12-29T05:24Z gh-52452322398 (x86_64, 50b8d87bdc): 562 step lines pass, 701 unit tests; faults 'a minimized window comes back' and 'Quit without a press' seen red.
- 2026-12-29T06:28Z The name menu's canvas entries never loaded in a snapshot: an open menu outside a Preview hides the rest of the canvas from the reader. Measured: no loop (at rest, 2 s of processor in 30 s). Entries are in a Preview now; picture job gh-52464547059.
- 2026-12-29T06:30Z assigned: kit-coordinator
- 2026-12-29T06:30Z Joined into kit/joint-70. What is left is the whole runs of that branch and its landing.
- 2026-12-29T06:30Z assigned: t2537-app-menu
- 2026-12-29T06:30Z Correction: only the format and its reader are joined into kit/joint-70. The menu under every app's name is still being checked by its agent.
- 2026-12-29T06:32Z Menu deliverable handed in at d03b621ee0. All checks green on x86_64 and arm64; pictures from gh-52464547059. The Flatpak format deliverable is another agent's.
- 2026-12-29T06:36Z The menu under every app's name is joined into kit/joint-70 with its checks green on both processors: Hide, Hide Others, Show All and Quit. Hiding takes the windows off the screen and the dock keeps the app's icon alone.
- 2026-12-29T06:36Z assigned: kit-coordinator
- 2026-12-29T07:38Z The early framework run of the 70th build shows a fault of this piece: walking along the bar with the arrow keys, the app's own menu does not open, because it finds nothing to stand at. It is repaired before the build lands.
- 2026-12-29T07:39Z t2537-walk: started on the three reds of framework run 52468829774, branch kit/t2537-walk from be59a1056f.
- 2026-12-29T07:42Z t2537-walk: cause of the walk's red: with a window in front the app's own menu is now the stop after the system menu, and bar-walk and wifi-question-stays did not know it. Checks, the menus crate's tests and the canvas entry's height repaired on kit/t2537-walk (065b3f0818). Hosted jobs gh-52474959304 (arm64), gh-52474980955 (x86_64), gh-52475000312 (fault, cargo test, tsc, pictures) started.
- 2026-12-29T08:14Z The red lines of the early run were the checks' own: with a window in front, the menu under the app's name is a new stop of the bar, and two checks did not know it. The menu does open when it is walked to.
  - The checks now go through it both ways, with a key held, and without a window, where it is not there. Green on both processors, and joined into the 70th build.
- 2026-12-29T09:04Z t2537-walk: the three reds are repaired on kit/t2537-walk (head 5fc52446be).
  - The walk's checks did not know the app's own menu is a stop; the menus tests made the old folder; the canvas entry was too short.
  - The accessibility bus was also a check's fault: the dock's force-quit check let a second bus take the session's socket.
  - Dock, memory, section and card-menu in that order: 156 passed, 0 failed on arm64 and x86_64 (gh-52483115451, gh-52483130337); without the repair 2 failed (gh-52483138726).
  - Pictures (gh-52485598732) show the app's menu drawn when walked to from both sides.
- 2026-12-29T09:52Z On main with the 70th build (321a7949e8), green in its checks. It stays open until it is seen on the test PC with image 26.

---
id: T809
title: Desktop: its parts in one program, the menu bar first
status: in-progress
owner: t430-menubar
area: kit
created: 2026-12-23
updated: 2026-12-23T12:55Z
---

## Goal

The owner, 2026-12-23, on T323: "I would do one program for the desktop parts, and then have files be its own app (with file dialogs, copy dialogs, and quick look part of that process)" (D236).

One program holds the desktop's parts: the menu bar first, then the overlays, the notifications, the dock and the launcher as each is built. Each part keeps its own folder and its own entries in the canvas; only the program that starts them is one.

It is one unit of the session. If it crashes, the session starts it again and windows are untouched (D86).

## Done when

- [ ] The menu bar runs from the desktop's one program, with a place where the next part is added in one line
- [ ] Killed while windows are open, it is back in under a second and the windows did not move; checked
- [ ] The image starts that one unit; agreed with the base system's coordinator
- [ ] The session's memory measured before and after on the test PC

## Log

- 2026-12-23T12:36Z started
- 2026-12-23T12:36Z Read D236. Working on the design only: how a part is written and started, what an error in one part does, how the program comes back, and what the bar's checks become. The interface is to be agreed with the agent of T808.
- 2026-12-23T12:41Z The design is written and pushed: kit/docs/proposals/desktop-program.md on kit/t809-desktop-program. Nothing is built or measured.
  - It uses the first shape of T808 and the coordinator's rulings of today: an error stops at a part, a timer that throws is logged and the program goes on, a part that keeps failing is left out.
  - Found on main while reading: when the bar's thread ends, its process stays alive with a dead bar, and the compositor restarts only a process that has ended.
  - Asked of the coordinator: who writes the part's boundary, and whether the compositor's limit of three restarts a minute should stay for the one program.
- 2026-12-23T12:41Z Agreed with the agent of T808: it gives the surfaces, known by their names; this task gives the part's boundary, the handler for timers and promises, and the process ending when its thread does. The page says so.
  - Waiting for the coordinator's ruling before any code.
- 2026-12-23T12:50Z Both rulings are in, and the work has started.
  - The kit coordinator: first the exit alone, on a small branch from main; then the part's boundary. The restart limit goes: the compositor waits longer each time and never stops.
  - The OS coordinator: one piece file, no unit. When a program is killed for lack of memory the whole session would end today; the base's coordinator adds the setting that prevents it (T704).
- 2026-12-23T12:50Z First step written, on kit/t809-exit, not compiled yet:
  - A piece whose JavaScript thread ends now ends its process with status 1, so the compositor starts it again. Before, the bar stayed on screen and answered nothing until the session ended.
  - The same holds for an app kept without its window.
  - The compositor starts a piece again after 100 ms, then after twice as long each time, 30 s at most, and never gives it up.
  - Next: the build and the checks this touches, on the remote machine.
- 2026-12-23T12:55Z The part's boundary is written, on kit/t809-desktop-program. Its types check; its tests have not run yet.
  - A part that throws is mounted again in the same update, then after 1, 2 and 4 s, and is left out at the fifth failure in a minute.
  - Its reserved space stays, empty, while it is away.
  - In a program with parts, an error in a timer or a promise is logged and everything goes on.
  - The compositor's change is in a workflow run (51336601307). The remote machine's queue is 13 jobs long, mine last.

---
id: T2798
title: Task Manager: Quit reaches an app that uses X11
status: in-progress
owner: Kit X11 quit agent
area: kit
created: 2026-12-30
updated: 2026-12-30T15:37Z
parent: T1151
---

## Goal

Seen on the installed image 31: Quit in Task Manager does nothing for VLC, an app that draws through X11. Task Manager says that it could not ask it to quit, and VLC's own Quit works.

The windows of an X11 app come from its own X11 server, which runs beside the app and not in it. The desktop looks for the app's copy by the process that the window came from, and so finds none.

## Done when

- [ ] Quit on an X11 app's row asks that copy's windows to close, and no other copy's
- [ ] Which copy is awake or busy is right for an X11 app too
- [ ] The copy is told by what Flatpak says of the connection, never by a window's title or class
- [ ] Checked on both processors, red without the change

## Log

- 2026-12-30T15:11Z started
- 2026-12-30T15:11Z Change written and pushed to kit/t2798-x11-quit: one rule says which copy a window is of; Quit, game mode and paused apps use it. Checks next, on hosted machines.
- 2026-12-30T15:37Z Passed on a hosted arm64 machine (gh-52777788363): 792 unit tests, clippy with warnings as errors, and the closing, game mode and paused checks. With the change taken out, the closing check fails in 6 lines. The same job now runs on x86_64.

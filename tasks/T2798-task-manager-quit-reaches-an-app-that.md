---
id: T2798
title: Task Manager: Quit reaches an app that uses X11
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-30
updated: 2026-12-31T08:45Z
parent: T1151
---

## Goal

Seen on the installed image 31: Quit in Task Manager does nothing for VLC, an app that draws through X11. Task Manager says that it could not ask it to quit, and VLC's own Quit works.

The windows of an X11 app come from its own X11 server, which runs beside the app and not in it. The desktop looks for the app's copy by the process that the window came from, and so finds none.

## Done when

- [x] Quit on an X11 app's row asks that copy's windows to close, and no other copy's
- [ ] Which copy is awake or busy is right for an X11 app too
- [x] The copy is told by what Flatpak says of the connection, never by a window's title or class
- [x] Checked on both processors, red without the change

## Log

- 2026-12-30T15:11Z started
- 2026-12-30T15:11Z Change written and pushed to kit/t2798-x11-quit: one rule says which copy a window is of; Quit, game mode and paused apps use it. Checks next, on hosted machines.
- 2026-12-30T15:37Z Passed on a hosted arm64 machine (gh-52777788363): 792 unit tests, clippy with warnings as errors, and the closing, game mode and paused checks. With the change taken out, the closing check fails in 6 lines. The same job now runs on x86_64.
- 2026-12-30T18:51Z Also passed on x86_64 (gh-52782563709), red the same way without the change. Tried with stand-ins only, not with VLC on an installed image. Known and left as is: whether an X11 window answers is what its X server says, so a hung X11 app may not be told as not answering.
- 2026-12-30T18:51Z checked: Quit on an X11 app's row asks that copy's windows to close, and no other copy's
- 2026-12-30T18:51Z checked: The copy is told by what Flatpak says of the connection, never by a window's title or class
- 2026-12-30T18:51Z checked: Checked on both processors, red without the change
- 2026-12-30T18:54Z Read and accepted by the framework's coordinator; joined into the branch of the desktop's 82nd build (7748660cf8). Its early full runs on both processors go now: 52817658088, 52817662387.
- 2026-12-30T18:54Z assigned: kit-coordinator
- 2026-12-30T23:24Z What is built of this is on main with the desktop's 82nd build (3fe5ae3bbe), checked on both processors. It reaches a computer with the image that takes this build, which OS decides. Open for the points left under "Done when".
- 2026-12-31T08:45Z Seen by Apps on image 34, on both processors: of two copies of VLC, Quit closed the chosen one and its X11 window, and the other's window and process stayed. Left: whether the busy or awake state is right for an X11 app's copy; not looked at yet on an image.

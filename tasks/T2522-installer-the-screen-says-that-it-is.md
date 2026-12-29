---
id: T2522
title: Installer: the screen says that it is ready as its program's window is there
status: in-progress
owner: t2315-between-people
area: kit
created: 2026-12-29
updated: 2026-12-29T03:16Z
parent: T2512
---

## Goal

On an installation stick the compositor starts one program full screen. The base system's trial in a virtual machine (T2512, 2026-12-29) found that it says ready only at its limit of 2 seconds, though the picture is on the screen after about 0.3.

The compositor waits for the first layer surface of each program of the shell (`shell.rs`, "How long the session's READY=1 may wait"). A program with an ordinary window has none.

It costs nothing a person sees today. Whatever starts after the screen on the stick waits for it.

In the same change: the image's check looks for the words `--size WxH` in the program for people, so a comment beside `USAGE` in `test_hooks.rs` says to keep them.

## Done when

- [ ] With a program that opens an ordinary window full screen and no other program of the shell, the compositor says ready as that window's first picture is on the screen, seen by a check that is red today
- [ ] With the desktop's own programs nothing changes: the session's checks of ready stay as they are and green
- [ ] The program that never draws is still followed by ready at the limit

## Log

- 2026-12-29T03:00Z started
- 2026-12-29T03:05Z Written on kit/t2522-ready-window (85329ff14a), from the 69th's tree: a program of the shell is in as a frame with its first ordinary window is on the screen; one that keeps space is still waited for until its zone. The comment beside the usage text is there.
  - Two jobs run: the headless check with three faults (gh-52438051125), and the start on a virtual card with two faults (52438188448, on a trial branch that never lands).
- 2026-12-29T03:16Z Seen on a virtual card (52438188448, the start's check alone, on a trial branch): 91 checks pass, 0 fail, both renderers.
  - With a program that opens a window over the whole screen, ready comes with the first frame that shows it (148 ms and 201 ms after the start in that run); without the change it came at 2000 ms, and the new check is red.
  - A program that draws late or never is still followed by ready at 2 s.
  - A second planted fault, ready as the frame is handed over and not yet shown, is red too.
  - The headless check runs again (gh-52439293583): two rows of mine were wrong in the first run, since a window over the whole screen has a desktop of its own.

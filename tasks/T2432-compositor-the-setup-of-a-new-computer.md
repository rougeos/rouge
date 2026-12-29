---
id: T2432
title: Compositor: the setup of a new computer has its program again
status: queued
owner: kit coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T17:06Z
---

## Goal

The setup of a new computer shows nothing: its one program is never started.

It runs in a session of the same kind as the sign-in screen, and since 093ecc9b6 (T2315) the compositor starts there only the program that draws the sign-in screen.

Found by OS on 2026-12-28 in the nineteenth image's tests (run 52330790450). No image that somebody has holds it.

## Done when

- [ ] The setup of a new computer has its program on the screen again, seen in an image's own test (OS: NW18, G26, G30)
- [x] A check that starts such a session and sees its program there, red without the repair
- [x] On main as a commit of its own, its number given to OS

## Log

- 2026-12-28T16:51Z On main as 53ad054d4 (843544da2 and its check 57cfcf88a). The setup's program starts, is on the screen, has its socket, and the session is not locked: green twice, and red with the fault put back. Left: OS sees it on the image.
- 2026-12-28T16:51Z checked: A check that starts such a session and sees its program there, red without the repair
- 2026-12-28T16:51Z checked: On main as a commit of its own, its number given to OS
- 2026-12-28T17:06Z The full compositor run on main (52341051503) is going; build, unit tests and clippy are green on both processors.

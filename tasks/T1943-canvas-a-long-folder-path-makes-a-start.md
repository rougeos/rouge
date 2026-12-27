---
id: T1943
title: Canvas: a long folder path makes a start wait 50 seconds and fail
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T03:41Z
---

## Goal

An off-screen drawing started from a folder with a long path drew its first picture and then stood still until its time ran out. The same entry from a shorter path took 0.6 s (seen by Apps, T775).

The path of the socket through which the drawing is asked was 106 characters. The system allows 104 on a Mac and 108 on Linux.

Work folders of agents are long, so this comes back. The socket needs a short path of its own whatever the folder is, inside the project's build folder.

## Done when

- [ ] A preview or an off-screen drawing whose folder has a long path starts as quickly as any other, seen with a path over 120 characters
- [ ] A socket that cannot be opened ends the start at once, with the reason and the path's length

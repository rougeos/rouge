---
id: T2636
title: Video: the video chip's pictures, the file's colors and its turn
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T19:28Z
parent: T1749
---

## Goal

The player on a real computer, after its first landing (T2627, T2632).

A video decoded by the video chip reaches the screen without a copy through the processor, in the right colors. What a phone writes into a file is shown as the phone meant it.

## Done when

- [ ] A video plays on the test PC and on a Mac by the video chip: sound and picture together, measured, and the processor hardly at work
- [ ] The colors are those the file names (matrix and range), on the chip's way and on the processor's
- [x] A video turned by a phone stands upright, and pixels that are not square are shown in their proportions
- [x] Where no sound can be played the picture plays in silence, and the file is not called unreadable

## Log

- 2026-12-29T17:04Z started
- 2026-12-29T17:12Z Built: silent fallback, turn and pixel shape, colour fields with NV12 on the processor's way, the chip's dmabuf way with fallback; no renderer fork change is needed. Checking on hosted runners.
- 2026-12-29T17:55Z Checks on hosted runners, both processors: player check 43 of 43, window part video all PASS, lint clean, 18 backend surface tests pass; each new check seen red with its fault in the job.
  - Window part went from 10 s to 18 s. Not tried: any video chip.
- 2026-12-29T17:55Z checked: A video turned by a phone stands upright, and pixels that are not square are shown in their proportions
- 2026-12-29T17:55Z checked: Where no sound can be played the picture plays in silence, and the file is not called unreadable
- 2026-12-29T17:58Z Result on kit/t2636-video-true at ec152226c0, not landed. Player check 17.8 s to 24.5 s (30 to 43 checks), window part 10 s to 18 s.
  - Items 1 and 2 need a machine with a video chip; the commands are in kit/docs/video.md, 'On a machine with a video chip'.
- 2026-12-29T18:00Z Read by the coordinator and in the seventy-fifth's joint branch (ec152226c0). Still to see: a real video chip, on the test PC and on a Mac, once an image has it (kit/docs/video.md, 'On a machine with a video chip'); and a phone's own file.
- 2026-12-29T19:28Z On main (cbceefe867). Left: a real video chip, on the test computer and on a Mac.

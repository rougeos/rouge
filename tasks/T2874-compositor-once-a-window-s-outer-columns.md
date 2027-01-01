---
id: T2874
title: Compositor: once, a window's outer columns were wrong under its title at the 1.75 scale
status: done
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T10:51Z
---

## Goal

A window's bar is whole from its first column to its last in every frame shown, at every scale.

In the whole desktop run 52911558414, on arm64 with the graphics renderer, the first and last pixel columns of a window's bar had another color than the rest, in the one row above its content. The same check had passed in every run whose log we keep, several hundred times, and nothing the compositor is built from had changed since the last of them.

The check waits only for the title's line and then judges that same picture, so it may have looked at a frame that was still on its way.

## Done when

- [x] The cause is known: a frame shown before it was finished, or the check looking too early
- [x] It is repaired where it is, and many rounds on both processors show it gone

## Log

- 2026-12-31T06:02Z Looking for it with many rounds that print the pixels and look again a moment later: gh-52912720955 (arm64), gh-52912742402 (x86_64).
- 2026-12-31T06:13Z Part 8 run again at the same commit: every check passes, and the whole desktop run 52911558414 is green with it. So it comes now and then. The repeated rounds go on to find which of the two it is.
- 2026-12-31T06:52Z 432 rounds on arm64 and 474 on x86_64, 5,436 looks at a window's bar. Two different things were found.
  - Six times (2 on arm64, 4 on x86_64) the outermost columns were wrong as first seen here. The very next picture was right each time, so it passes by itself. Whether a person could see it for one frame is not known yet.
  - Twice (once on each) the screen never took the scale it was asked for, and the four checks of that scale failed. The check throws away the answer to its request, so the reason is not in the log. A likely one: it starts as soon as the control socket's file is there, which can be before the compositor listens.
  - The 84th build landed with this open: it corrects itself, and nothing says that the build brought it.
- 2026-12-31T06:52Z assigned: t2874-window-edges
- 2026-12-31T06:55Z Both causes read in the code and in the failed rounds' pixels; to be proven by making each happen on purpose.
  - Columns: the frame is whole. The check judged it before the painter's rim had come; until then the compositor draws its own white rim, on the outer columns. The check's test painter has a clear rim.
  - Scale: the control socket's file is there before the compositor listens.
  - Repair in the check, commit pushed on kit/t2874-window-edges.
- 2026-12-31T07:37Z Both proven and repaired in the check, head 286671d912 on kit/t2874-window-edges.
  - A painter taking 300 ms an answer: without the new wait the bar check is red at all three scales (at 1.75, the same columns 432 and 766), with it green; both renderers, both processors.
  - 300 ms between the control socket's bind and listen: without the new wait every first request is refused and the same failures appear; with it green.
  - Rounds at 1.75 after the repair: 3456 looks on arm64 and 1836 on x86_64, none broken (before: 6 of 5436).
  - The frame a person gets is whole: the outer columns held the compositor's own stand-in rim.
  - Every headless step on arm64 in eight hosted parts: one failure, held_pictures, which fails the same with the old start() in that container (no graphics device).
- 2026-12-31T07:37Z checked: The cause is known: a frame shown before it was finished, or the check looking too early
- 2026-12-31T07:37Z checked: It is repaired where it is, and many rounds on both processors show it gone
- 2026-12-31T07:38Z In the 85th build, read by the coordinator. Both faults were the check's: it judged the edge before the painter's rim had come, and it asked the compositor before that listened. Each was made to happen on purpose, red without the repair and green with it. A person never saw a broken frame. Open until the build's full run is read.
- 2026-12-31T09:16Z assigned: kit-coordinator
- 2026-12-31T09:16Z In the 85th desktop build, whose last whole runs on both processors are going now. It reaches main when they are green.
- 2026-12-31T10:51Z done

## Result

On main with the 85th desktop build. Both faults were in the check, not in what is drawn; a person never saw a broken frame.

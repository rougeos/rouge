---
id: T2218
title: Lock: the program that draws the approved lock screen
status: in-progress
owner: t2218-lock-program
area: kit
created: 2026-12-27
updated: 2026-12-27T23:29Z
parent: T1276
---

## Goal

Today a locked desktop shows the compositor's own cover: a plain color, a padlock and a field with dots. The lock screen that the owner approved exists only as a prototype.

This is step 5 of the design page (`desktop/compositor/docs/proposals/lock-and-sign-in.md`, sections 4 and 12): a program of its own, `kit/apps/lock`, started by the compositor, that draws the approved look with the real time and person, the field at the bottom (T1618).

It never sees the password. When it dies or hangs, the cover takes its place and unlocking goes on.

The shared pieces of the lock screen's look come from the setup's draft (T1945).

## Done when

- [ ] The lock program draws the approved look over the locked desktop: time, person, field with its dots, Caps Lock, the wait that is left, on every display
- [ ] Killed, stopped or missing in the middle of a password: the cover stands, the dots go on, the password still opens
- [ ] No letter of the password ever reaches it, and it has no word for "unlock"; a letter typed while one of its menus is open is in the field
- [ ] What it may say to the compositor is read by both outside readers before it lands
- [ ] Pictures against the approved ones, and seen on an image

## Log

- 2026-12-27T22:36Z assigned: t2218-lock-program
- 2026-12-27T22:36Z started
- 2026-12-27T22:41Z The plan for the three hand-ins is with the coordinator: the shared look, the line between the compositor and the program, the program.
  - No code is written before the answer. The branch is kit/t2218-lock-program, with no commit yet.
- 2026-12-27T22:47Z The coordinator's answer: the plan holds, the shared look begins now, the line after it.
  - Changed: a sleep waits at most 0.3 s more for the program's picture once the screen is seen locked; the first frame after a wake never shows an old time as if it were now.
- 2026-12-27T22:50Z Plan accepted, in three parts: the shared look as a package, the line between the compositor and this program, the program itself. A sleep never waits for this program longer than 0.3 s; the compositor's own cover stands in for it.
- 2026-12-27T23:13Z Hand-in 1, the shared look (`kit/packages/lock-look`), is at d5ebc960d on kit/t2218-lock-program.
  - Job gh-52184357277 drew every prototype from the package and as main has them, and compared pictures byte for byte and props one by one.
  - 248 of 252 pictures are the same. Two are the held 'signing in' entry: only the edge pixels of its four rounded corners differ, by 8 of 255 at most, because it now uses the same black stage as the moving entry. Two are the emoji picker, which prints its own measured time.
  - Both faults put in on purpose were seen (24 pictures, 14 props). The parts lock-screen and prototypes: 0 failures, five motion timings UNJUDGED on that runner.
  - The whole kit workflow is started on both types.
- 2026-12-27T23:29Z Hand-in 2, the line: the second build compiles, 496 unit tests pass, clippy is clean (job gh-52187090366, arm64).
  - Two lines of the new check were red, both by a fault of the check: it read the window's color at the point where the pointer stood. One more part of it stopped with an error of its own. Repaired.
  - Running: the third build with ten steps of the check on both renderers (gh-52188277100), and fourteen planted faults (gh-52188282389).
  - The line now names every output, the main one first, so that the program needs no list of its own.
  - Hand-in 3 is begun: the program's end of the line, its declaration, and a question the framework did not have: whether every surface has given the compositor its picture (surfacesHanded). A frame's presentation does not say it: the compositor shows nothing of the program before the program has said that it drew.

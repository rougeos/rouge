---
id: T2218
title: Lock: the program that draws the approved lock screen
status: in-progress
owner: t2218-lock-program
area: kit
created: 2026-12-27
updated: 2026-12-27T22:50Z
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

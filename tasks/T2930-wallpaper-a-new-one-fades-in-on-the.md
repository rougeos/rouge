---
id: T2930
title: Wallpaper: a new one fades in on the desktop
status: in-progress
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T16:42Z
parent: T372
---

## Goal

The owner, 2026-12-31, on the Settings design (T372):

"Also, in the same way that we animate the wallpaper blur preview, we should animate a wallpaper change (on the real wallpaper + the previews of the wallpaper page)."

This task is the real wallpaper: the desktop's and the locked screen's. The previews on Settings' Wallpaper page are part of the design round in T372, with the same length and curve, so that both move together.

The new picture must be ready before the fade begins: a large photo takes a moment to read, and nothing may show in its place.

## Done when

- [ ] A new wallpaper fades in over the one before, on the desktop and on the locked screen, with no black or plain frame between, also as wallpapers change by themselves
- [x] Choosing three quickly ends on the last one, with no jump
- [x] With reduced motion it changes at once

## Log

- 2026-12-31T10:36Z assigned: t2930-wallpaper-fade
- 2026-12-31T10:42Z started
- 2026-12-31T10:42Z Read how the wallpaper is drawn: the compositor draws it itself; the locked screen shows none of it today (a plain cover, then the lock program's gold), so this work changes the desktop only. Plan: the new picture waits on the card until every screen has its own, then fades in over the old one in 0.2 s (the curve of the lock-picture blur in Settings); a choice made meanwhile waits and fades in after.
- 2026-12-31T10:55Z Built and pushed on the work branch (5962a82803 and one fix after it); the hosted arm64 run of build, unit tests, clippy and the two wallpaper checks is running.
- 2026-12-31T11:12Z The hosted checks found a real fault: pixman drew the new picture in place of the old one during the fade (a nearly black frame). Fixed; running again.
- 2026-12-31T11:40Z Both wallpaper checks pass on pixman and OpenGL on the processor, unit tests (814) and clippy clean on arm64. A fade frame at 3840x2160 takes about 31 ms on pixman and 70 ms on OpenGL on the processor. Now running the whole desktop workflow on both processors, and the same check with the fade switched off to see it fail.
- 2026-12-31T11:46Z With the fade switched off the new checks fail in 11 places; with it they pass. Waiting for the whole desktop run (52958040195).
- 2026-12-31T12:15Z checked: Choosing three quickly ends on the last one, with no jump
- 2026-12-31T12:15Z checked: With reduced motion it changes at once
- 2026-12-31T12:15Z Ready for review at 3c21d5d425 on kit/t2930-wallpaper-fade: the whole desktop workflow passes on both processors (run 52959957094, second attempt).
  - In the first attempts one app-menu check and one password-dialog check each failed once, in different jobs, and passed on the rerun; neither touches the wallpaper.
  - The first Done-when item is left open: the locked screen shows no wallpaper today, so only the desktop fades.
- 2026-12-31T12:16Z Read and joined into the desktop's 86th build. A new wallpaper fades in over 0.2 s on every screen at once, and the bars' tint and blur follow. Green on both processors.
  - The locked screen shows no wallpaper today, so nothing fades there.
  - Left: seen on the laptop, with a real graphics chip.
- 2026-12-31T12:16Z assigned: kit-coordinator
- 2026-12-31T16:42Z On main in build 86 (77bfc5ef59); its whole runs were green on both processors (desktop 52989870705, kit 52989867073).
  - Left: the locked screen, and wallpapers that change by themselves.

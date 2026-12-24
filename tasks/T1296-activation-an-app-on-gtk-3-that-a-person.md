---
id: T1296
title: Activation: an app on GTK 3 that a person starts comes to the front
status: in-progress
owner: t378-toolkit-look
area: kit
created: 2026-12-24
updated: 2026-12-24T07:43Z
parent: T511
---

## Goal

Seen on the test PC by the base system's coordinator: a press on the development strip's "GTK dialog" opened the dialog behind the window in front, with a mark that it asks for attention.

The strip passes its press on, as our launcher does. It gives it under the newer of two names. GTK 3 reads only the older one, by its sources; GTK 4 reads both, and other desktops give both.

So every GTK 3 app started by a press has this fault, from the launcher too. T511 tried GTK 4, Qt and two browsers, and not GTK 3.

## Done when

- [ ] GTK 3 is in test/toolkits/activation.py: with the new name alone its window stays behind, with both names it comes to the front, on both processors
- [ ] What we start for a press gets the token under both names: from an app's own start, from the launcher, to open a file, and over the bus
- [ ] Our own apps take the older name out of their environment at their start, so that nothing they start inherits it; a check fails without it
- [ ] It is known whether Flatpak passes the older name into a sandbox, and written down

## Log

- 2026-12-24T07:00Z started
- 2026-12-24T07:04Z Branch kit/t1296-gtk3-token (1acd47878): the toolkit check starts GTK 3 too, and every toolkit with the token by both names, by the new one, and by none
  - a call over the bus is tried the same three ways, for GTK 4 and GTK 3
  - a first job runs on arm64 (gh-51532421875): also GTK apps typed in a real terminal that was itself started with both names, and a GTK 3 app of the store's in its sandbox
  - no code of the framework yet: the measurement comes first
- 2026-12-24T07:14Z Measured on arm64 (gh-51532421875): GTK 3.24.52 reads only the older name, as its source says
  - started, started again, and called over the bus: with the new name alone its window opens behind with the mark, with both it opens in front, before its first picture
  - GTK 4, Qt, Firefox and Chromium with both names: as with the new one alone. Each uses the token once, and a second use of it brought nothing forward
  - Flatpak passes both names into a sandbox: a GTK 3 app of the store's opens behind with the new one alone, and in front with both
  - a real terminal started with both leaves neither to its shell, and GTK 3 and GTK 4 apps typed in it open in front
  - the same runs on x86_64 now (gh-51533859775), with one more case: a program that does leave the older name, used, to what it starts
- 2026-12-24T07:15Z The image's side: the development strip's script passes the second name on when it is set. It is written and goes to main with the next landing of the base; it does nothing before the pin that brings Kit's part.
- 2026-12-24T07:22Z The framework's change compiles and its own tests pass (gh-51533903932, arm64): 383 of kit-core's units, 67 of the backend's, the interface's list written again
  - 0dcf04490: the list, and the compositor's page with what was measured
  - the full checks run on it (51535123707, arm64 and macOS)
  - the base system's side of it, one line in rouge-dev-app, is written by its coordinator (#9628)
- 2026-12-24T07:34Z x86_64 (gh-51533859775): a GTK 3 app of the store's in its sandbox behaves as on arm64, in front with both names and behind with the new one alone
  - the other toolkits were not there: the check's fetch.sh took 32-bit packages too, which do not resolve. It had never run on x86_64. Repaired in the job, and run again (gh-51537113896); the same line goes into the branch when its full run has ended
- 2026-12-24T07:43Z x86_64 (gh-51537113896): every figure as on arm64. GTK 3 behind with the new name alone, in front with both; the others unchanged by the second name
  - a used token left behind under the older name does no harm: GTK 3 and GTK 4 apps typed in a terminal that leaves one open in front, as without it
  - GTK 3's window in the scroll check moves as before (6.3 times)
  - the checks are now broken on purpose, one piece at a time (gh-51538549233)

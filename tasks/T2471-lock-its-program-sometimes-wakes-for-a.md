---
id: T2471
title: Lock: its program sometimes wakes for a few seconds after its start
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-28
updated: 2026-12-28T20:50Z
---

## Goal

The program that draws the locked screen is to sleep while the desktop is open. The check `lock.rests-while-open` counts its wakes for 5 s shortly after its start, and was red once in a joined run.

What is known (2026-12-28, hosted runs, arm64):

- Once in 246 starts it woke 87 times in those 5 s, 86 of them the main thread's. That was on a busy machine.
- 3 s later no thread of it woke any more. So it is a burst after the start that ends by itself, and no loop that goes on.
- At rest the main thread sleeps with no time set.

What is not known:

- What makes the burst. Another 142 starts on a busy machine, with a look at the thread during it, did not show it again; they are among the 246.
- Whether it is as old as the program. About 146 starts of `main` did not have it, which is too few to say no.

It costs nothing that a person sees. The check is red about once in some hundred runs until this is done.

## Done when

- [ ] What wakes the program is named, from a run in which it was seen
- [ ] It is repaired, or the check waits for the rest that it then comes to, with the reason beside it

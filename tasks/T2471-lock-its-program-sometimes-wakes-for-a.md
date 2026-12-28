---
id: T2471
title: Lock: its program sometimes wakes for a few seconds after its start
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-28
updated: 2026-12-28T22:25Z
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

## Log

- 2026-12-28T21:34Z assigned: t2386-drawn-icons
- 2026-12-28T21:35Z Given to t2386-drawn-icons by kit-coordinator (#17272). First the reading: what of the program can wake its main thread some 15 times a second, a second after its start, and then no more.
- 2026-12-28T21:35Z started: t2386-drawn-icons: reading first
- 2026-12-28T21:39Z Read, before any run. What it can be:
  - Not V8 on the main thread. The program's JavaScript runs in a worker thread; its main thread is the renderer's loop and runs none while the surface is open. In the one start that was looked at, the worker did not wake at all.
  - Not the compositor's frames: a surface that nobody sees gets its frame callback once a second.
  - So it is a time that the renderer's own loop sets, and sets again. Which one is not known: the loop has some twenty.
  - A hint in that job's log: the burst was at its 20th start, and every second start had nothing kept from before (no shader cache). So was the first red line, in a joined run on a fresh machine. The other starts of that kind, some 100, did not have it.
  - Running: gh-52391240685 (arm64, 3 at a time, under 0, 4 and 12 busy loops, each start with nothing kept). The main thread is under strace from its start: a burst says which time it was set to, or what came in.
  - kit/t2219-network has a change of this check already (2d4fbd798): a burst is told as KNOWN, and the rest after it is judged.
- 2026-12-28T22:25Z First trial (gh-52391240685): 138 starts with the main thread under strace, none with the burst. strace itself may keep it away, so this says little.
  - What it showed of a usual start: the loop sleeps 2 s after its last frame, wakes once by its own time, and gives back what it does not need: it asks a worker thread to trim the heap, asks the compositor once, reads the memory's state from some small files, and sleeps with no time set. All of it takes 3 ms.
  - So one wake is usual, and the work after it is where many short sleeps could come together. That is a guess until a burst is seen.
  - Running: gh-52398691179, 4 at a time, nothing attached to the program: its sleeps are looked at from outside every 2 ms, with the call it is in.

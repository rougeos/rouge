---
id: T2471
title: Lock: its program sometimes wakes for a few seconds after its start
status: in-progress
owner: t2386-drawn-icons
area: kit
created: 2026-12-28
updated: 2026-12-29T04:31Z
blocked: waits for the next burst in a joined run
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
- 2026-12-28T23:08Z Second trial ended (gh-52398691179, arm64, 4 copies on 4 processors, nothing attached): 302 starts, no burst; the main thread woke 1 to 3 times from the second to the sixth second after its being ready. With the first trial that is 440 starts without one, so load alone is not it.
  - In about one start in seven the pool's threads woke 6 or 7 times and a timer once, the main thread not more than usual.
  - Next (third trial): what a joined run has and mine had not is a machine short of memory, that has dropped what it held of the program's files. The step the renderer takes 2 s after its last frame runs code for the first time; read from the disk, each piece puts the main thread to sleep once. The trial has the kernel forget those files before the start, or a second after it, and counts the sleeps beside the reads from the disk.
- 2026-12-28T23:29Z Third trial (gh-52405402972): 71 starts, no burst, and it names nothing.
  - It was to read the program's files from the disk again, but they did not leave memory: no fault of the disk in any start. The guess is neither shown nor ruled out.
  - Over 500 starts in three trials without a burst, so no more trials. Next: the check records what the main thread sleeps in during the first five seconds, and prints it only at a burst.
- 2026-12-28T23:29Z The third trial (71 starts) named nothing, and over 500 starts gave no burst. No more trials: the check records by itself what the main thread sleeps in, and prints it only when a burst comes in a joined run.
- 2026-12-28T23:30Z The recorder is in the check: 30c5c4f543 on kit/t2471-lock-wakes, from kit/joint-68. It adds no time, and prints what the first thread slept in only at a burst.
  - A hosted job runs the part as it is, and then with a burst made by hand, to see the line come.
- 2026-12-28T23:42Z The recorder's first try is red, and by its own fault: the lock's program lets no other look into it (its system call and its wait are not to be read), so the check stopped there.
  - It now takes what can be read: each thread's wakes, how many ms lie between those of the first one, its page faults, those from the disk, and its CPU time.
  - A new job runs the check as it is and with a burst made by hand.
- 2026-12-29T00:00Z The recorder works (gh-52410602894): the part lock as it is has 34 PASS and no KNOWN line; with a burst made by hand 34 PASS and one KNOWN line, with each thread's wakes, their rhythm, the faults and the CPU time. Handed in for the 68th: base 62847bd06d, head 2836db31db.
- 2026-12-29T00:00Z blocked: waits for the next burst in a joined run
- 2026-12-29T00:07Z The recorder is in the 68th's joint tree: the next burst in any run says at what rhythm the program woke, and whether it read from the disk.
- 2026-12-29T04:31Z Nobody works on it at the moment: what is left waits for the owner, an image or a later build, and the coordinator holds it.

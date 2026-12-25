---
id: T1520
title: Memory: the computer keeps answering when what fills it does not compress
status: done
owner: t1308-guard
area: os
created: 2026-12-25
updated: 2026-12-25T11:22Z
parent: T1308
---

## Goal

When an app fills the memory with data that does not compress (pictures, video, encrypted files), a computer with 8 GB must go on answering, and the memory guard must come in time.

Compressed memory helps with data that compresses. For the rest it frees nothing, and the readings the guard judges by look healthy until late.

Found by the trials of T1308. It has to be settled before pausing is switched on; it does not hold up the guard's landing, which only writes to the journal.

## Done when

- [ ] Which part comes late is known from a measurement: the guard's own turn, its reading, or the kernel's
- [ ] The trials' cases on 8 GB, each three times: the pause comes and nothing is ended, or it is said plainly which case stays with the kernel
- [ ] The healthy loads of T1308 are never paused with the change in
- [ ] The largest stall of a program in the session is measured before and after, on 4, 8 and 16 GB

## Log

- 2026-12-25T02:50Z started
- 2026-12-25T02:50Z Started. Trials only, in the order given: the guard's own turn, the rule, the kernel's reserve.
- 2026-12-25T02:54Z Trial build of the guard made outside the branch (timing of each look; the second rule behind a switch). Replayed on the recorded traces: the price counted from 16 MiB would pause two healthy loads, from 64 MiB none, runaways caught no later. VM runs started.
- 2026-12-25T03:27Z A and B tried alone and together, each of the three cases once: none keeps the program paused and alive yet. The traces point at the guard's push-out after a pause when the data does not compress. Now: that alone as a check, then C.
- 2026-12-25T04:26Z A alone, B alone, both, and C's four settings run once on the three cases. So far: the guard is late between its reading and its write, which A mostly cures; B pauses at the first outflow; none of them yet keeps the program paused. Now: all three together.
- 2026-12-25T04:47Z All three together: the pause lands within a second of the first outflow and the machine no longer stalls in the runs with the larger scale factor; the paused program is still ended some seconds later in most. Now: repeats and the healthy load.
- 2026-12-25T05:23Z A with B and C, three more rounds: the pause lands at once and the machine keeps answering, but the paused program was ended within a minute in all nine. The load of three apps at 40 percent each is paused by today's rule too, so it is not a healthy one. Now: a fourth step from the coordinator on top, three rounds, then the healthy loads.
- 2026-12-25T05:54Z Fourth step, three rounds: the machine keeps answering in all nine, but the paused program was still ended in all nine, when the session asked for more memory than was left. Now: the same without that asking, to see the thaw with the program still there, and one healthy load as today.
- 2026-12-25T05:57Z Decided on the trials: the guard's loop gets a fixed place ahead of ordinary programs, it reads what the last memory put away really cost, and the kernel starts making room earlier (how much earlier is still being tried). A limit on the paused program's swap is not taken: it did not save the program and would have to be undone in every way out. What would save it is swap on the disk (T086), which is tried next with the same cases.
- 2026-12-25T06:08Z Fourth step without the session asking for more memory: the paused program stayed for two minutes in all three, and was ended within seconds of the thaw, as expected for one that takes memory without end. With today's settings the 36 percent load is left alone; with the new ones it was paused, once: that goes into the choice of the reserve.
- 2026-12-25T06:09Z The last series is read. With all four changes and nobody asking for anything, the paused app was alive after two minutes, three times of three. As soon as a window opens and a password is checked, there is no memory left for both, and the kernel ends the app.
  - Taken: the guard's place ahead of ordinary programs, and the real price of the last memory put away.
  - Not taken for now: making room earlier. It costs about 340 MB on a computer with 8 GB, all the time, for a rare case. It is looked at again beside swap on the disk (T086), which is the next trial.
- 2026-12-25T06:25Z A (by the unit) and B committed on base/memory-guard as 0e1629713, not pushed; C stays a trial value, D is not taken. Unit tests 47 pass; MG1 with them passes, 31 of 31, in a 4 GiB aarch64 VM. Next: the trial of swap on a disk behind zswap.
- 2026-12-25T06:30Z Swap on a second test disk behind zswap: a first run paused the program and it stayed through a dialog, a password check and go on. The three cases, guard on and off, three times each, are running.
- 2026-12-25T07:02Z Disk swap, first repeat: guard on, the program survived dialog, password and go on in one case of three; the computer was silent for longer than 2 s in all, so each will be tried with the larger reserve too. The run was cut off from outside and is resumed.
- 2026-12-25T07:43Z Disk swap: some repeats ran over one another after a script stayed alive and are thrown away; only the first repeat stands. The rest runs again, a freshly booted machine for each run.
- 2026-12-25T09:22Z Swap-on-disk trial, all repeats done (table in the report): the paused program survives the dialog and password check in the two smaller cases, not in the largest one; no setting keeps the person's session answering at all times.
  - Now: a short series for the open point on T1308 (memory going into and out of compressed swap at once).
- 2026-12-25T09:42Z Swap on disk was tried as a way out (T086). It does not end the silences: more than 2 seconds in 11 of 27 runs. An earlier reserve made the worst one shorter and let the guard act in every run, but did not reach the goal, on few runs. What is left is to find what the person's session waits for in those seconds, before another setting is tried.
- 2026-12-25T09:42Z Correction to the entry before: 12 of 27 runs, not 11.
- 2026-12-25T11:05Z Measuring what the person's session waits for while it does not answer: thread states and kernel stacks from a recorder locked in memory, on swap on disk and on compressed swap.
- 2026-12-25T11:21Z What the session waits for, measured with kernel stacks, three runs each on swap on disk and compressed swap.
  - The session's ticker never stopped for 1 s, so the long silences seen before are not explained.
  - The slow one was the password check (worst 18 s on disk, 8 s compressed): the kernel makes it free memory itself before it gets new pages. Session pages were not read back.
  - A ceiling on the apps' memory, tried once each: worst 2 s on disk, 4 s compressed. One run each is not proof.
- 2026-12-25T11:22Z done

## Result

Measured, not cured. The guard's turn and its price rule are on its branch (T1308). What keeps a person waiting while memory is full is the password check, which has to free memory itself; the session's own programs keep answering. The long silences seen before did not come back in six runs, and are not explained: they went with a pause that came late or never. What is left is in T1542: the pause in time, and a ceiling on the apps' memory as a candidate.

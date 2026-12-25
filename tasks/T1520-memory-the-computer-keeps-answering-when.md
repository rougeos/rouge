---
id: T1520
title: Memory: the computer keeps answering when what fills it does not compress
status: in-progress
owner: t1308-guard
area: os
created: 2026-12-25
updated: 2026-12-25T05:57Z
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

---
id: T274
title: Scheduler tuning: the compositor and our interface first, and a game mode
status: in-progress
owner: t274-smooth
area: os
created: 2026-12-21
updated: 2026-12-26T00:20Z
---

## Goal

Scheduler tuning so that the compositor and our own interface (the shell, the quick launcher and the like) stay responsive at all times, whatever else the machine is doing,

and a design for a game mode (D182, the owner, 2026-12-21: 'always give priority to the compositor and our UI (quickl launcher, and so on) so that they feel responsive at all times. We might also need some sort of game mode.').

Later work, after the bricks.

Today the image only weights the session's own services ten to one over apps for processor time (session.slice 1000, app.slice 100), which shares the processor under load but bounds no delay.

## Done when

- [ ] Measured on the lab desktop, under a processor-bound load, memory pressure and heavy disk writes: the compositor's missed frames, the delay from input to picture, and the time for the launcher to open
- [ ] A proposal from those measurements: which levers (weights, a low-latency or real-time class for the compositor's frame thread, the kernel scheduler's settings or a loadable policy, I/O and memory protection) and what each costs
- [ ] What a game mode is, with the desktop's coordinator (Q212), put to the owner

## Log

- 2026-12-25T22:39Z assigned: t274-smooth
- 2026-12-25T22:39Z started
- 2026-12-25T22:39Z Started now instead of after the bricks. The Mac coordinator passed on today, as the owner's words: consistent 120 Hz with headroom, also on an M1 with a 5K display, with work on every layer of the render stack.
  - The base's layer is who gets the processor, the disk and the memory, and how late the compositor's thread runs once it is woken.
  - Seen on the test PC today: that thread has the same ordinary priority as an app's. The ten-to-one weight shares the processor out; it does not bound a wait.
  - First a script that measures, run on the test PC by the coordinator. Then a proposal from its figures. Nothing in the image changes before that.
- 2026-12-25T22:39Z Stage 1 started: a measuring script (lab/smooth.sh), rehearsed in a VM here. Worktree on base/smooth.
- 2026-12-25T22:45Z lab/smooth.sh runs in the VM: cpu load, slice and real-time levers in force, all put back.
  - Kernel lockdown refuses the preempt switch at run time.
  - Added: one line per row for programs, wake-to-run median, 99th, longest, and the 0.5 ms verdict.
- 2026-12-25T23:04Z Stage 1 done: lab/smooth.sh committed on base/smooth, not pushed.
  - Rehearsed in a VM: every part ran, levers read back, all put back, also after a kill and Ctrl-C.
  - Not run at run time: preempt=full (lockdown refuses); io.cost (not in the aarch64 kernel).
  - Waiting for the coordinator's run on the test PC.
- 2026-12-25T23:05Z The coordinator has read the measuring script and runs it on the test PC now: every load, each with today's settings and then with one change at a time.
- 2026-12-25T23:12Z Read on the test PC, the desktop with a window in motion under seven loads.
  - No frame is missed under any of them, on a fast computer with a 60 Hz screen.
  - The wait of the drawing thread stays inside the target when the disk is busy or memory is full. It does not when every core is busy: there an ordinary thread that wakes waits for the kernel's next tick.
  - A low real-time priority for that one thread keeps it inside the target under every load. A shorter slice of time and the two ways to weigh the disk change nothing that can be measured, and are dropped.
  - Next: the design, with a bound for a compositor that loops, and with nothing passed on to the programs it starts.
- 2026-12-25T23:39Z Stage 2 design written, nothing built in the image.
  - Script repaired and given an option to run on two processors; committed on base/smooth, not pushed.
  - Waiting for the coordinator.
- 2026-12-25T23:43Z The design is read and accepted; nothing of it is in the image yet.
  - The drawing thread alone gets a low real-time priority. It asks for it at its start and then gives up the right to ask, so no app and no other thread can have it.
  - When it does not rest, or takes too large a share of a processor, it goes back to an ordinary thread for the rest of the session. The session stays.
  - Tried on the test PC with only two processors on: the target holds under every load, and the other programs lose nothing that can be measured.
  - To measure before it is built: the longest stretch the thread works without a pause.
  - For apps' own drawing: a tick of 1 ms in place of 4 ms on aarch64, with the kernel's next version, once its cost in power is known.
- 2026-12-26T00:02Z lab/smooth.sh --longest is ready on base/smooth and passes in a VM.
  - It prints the drawing thread's longest run without sleep and its highest share of a second, per step.
  - Steps: session start, scale change, away to terminal 1 and back, picture, five apps, a blurred window dragged, a window dragged over it; sleep only with --sleep.
  - No wallpaper change exists on this desktop yet, so that step is skipped and says so.
  - In the VM the audio services' data threads are not real time while a silent stream plays.
- 2026-12-26T00:02Z Spec 34 section 9 (proposed) and a line in os/docs/mac-vm.md are committed on base/smooth.
  - Order of work for the real-time change: desktop builds from section 9, OS adds the unit's two lines and the image test, then an outside reading by both readers, then main.
  - Open for the soft limit and the share bound: the --longest figures from the PC and the laptop.
- 2026-12-26T00:06Z The longest stretch without a pause is measured on the test PC, from a start of the desktop to windows dragged fast, a sleep included (lab/smooth.sh --longest). It is far below the limit proposed. The laptop is next; the limit is set from the slower of the two.
  - The design is in specs/34-session.md, section 9, on the branch. The desktop builds its part (T1566).
  - Both outside readers read it before it lands.
  - On the way: sound has no priority after a start of the computer (T1570).
- 2026-12-26T00:20Z base/smooth: --cold added and rehearsed (the caches come back, also from a run stopped part-way); each row has realtime=, unknown until the compositor says it.
  - Spec 34 section 9: soft limit 500 ms proposed, both RTPRIO limits, a child's limits in the image test, the word in info is named realtime.

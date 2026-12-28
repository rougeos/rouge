---
id: T274
title: Scheduler tuning: the compositor and our interface first, and a game mode
status: done
owner: t274-smooth
area: os
created: 2026-12-21
updated: 2026-12-28T11:19Z
---

## Goal

Scheduler tuning so that the compositor and our own interface (the shell, the quick launcher and the like) stay responsive at all times, whatever else the machine is doing,

and a design for a game mode (D182, the owner, 2026-12-21: 'always give priority to the compositor and our UI (quickl launcher, and so on) so that they feel responsive at all times. We might also need some sort of game mode.').

Later work, after the bricks.

Today the image only weights the session's own services ten to one over apps for processor time (session.slice 1000, app.slice 100), which shares the processor under load but bounds no delay.

## Done when

- [x] Measured on the lab desktop, under a processor-bound load, memory pressure and heavy disk writes: the compositor's missed frames, the delay from input to picture, and the time for the launcher to open
- [x] A proposal from those measurements: which levers (weights, a low-latency or real-time class for the compositor's frame thread, the kernel scheduler's settings or a loadable policy, I/O and memory protection) and what each costs
- [x] What a game mode is, with the desktop's coordinator (Q212), put to the owner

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
- 2026-12-26T02:23Z A simpler way holds the target, and takes the place of the real-time design (D419).
  - The kernel runs a woken thread at once (preempt=full), and the drawing thread asks for a short time slice. Either alone misses the target; both together hold it under the three loads that failed, also with two processors only.
  - Cost, in alternating starts of the test PC: none for computing, for programs that wake each other, for fresh memory and for the power at rest; starting very many tiny programs is 4 to 7 % slower.
  - The kernel's half is in base/next-1226 for x86_64, with a check in P2. The slice is one value in the compositor (kit, told by message). aarch64 after a reading on the laptop (mac, asked by message).
  - An outside reading of the real-time design advised trying this first. That design stays the fallback.
- 2026-12-26T03:00Z In base/next-1226's full run (51883545018, green on every job: 261 checks pass, 6 only record, none fails). It lands on main now.
- 2026-12-26T04:27Z The kernel's half is on the test PC since 1.20261226.5413 (`preempt=full`). The desktop's half is in its twenty-second build, in its full run (T1579).
  - Cleaning up, the coordinator deleted the raw files of three late readings (full preemption alone, with a lower priority for the load, with two loads) without keeping a copy. Their outcome is in D419. The same readings are taken again with the built image, so nothing is lost for good.
- 2026-12-26T06:07Z The readings before the desktop's half are taken, on the test PC with the kernel's half alone (1.20261226.5413): at rest, with every processor busy, with many short programs, and with large writes beside them. No frame was missed in any; the drawing thread's wait is within the target at rest and over it under each load.
  - The desktop's half is on main (T1579). The same readings are taken again once its image is on the test PC.
- 2026-12-26T06:07Z blocked: Waits for main's next image on the test PC, which has both halves; the coordinator takes the readings. No agent is on it.
- 2026-12-26T07:16Z unblocked
- 2026-12-26T07:16Z checked: Measured on the lab desktop, under a processor-bound load, memory pressure and heavy disk writes: the compositor's missed frames, the delay from input to picture, and the time for the launcher to open
- 2026-12-26T07:16Z checked: A proposal from those measurements: which levers (weights, a low-latency or real-time class for the compositor's frame thread, the kernel scheduler's settings or a loadable policy, I/O and memory protection) and what each costs
- 2026-12-26T07:16Z Read on the test PC with main's own image, which has both halves (1.20261226.5429), with the same command as before it.
  - With every processor busy, with many short programs, and with large writes beside them, the drawing thread now runs within half a millisecond of its wake in 99 of 100 frames. Each of the three missed that before.
  - No frame was missed, and at rest nothing changed.
  - The desktop's drawing thread has the short turn, and in each of our apps the two threads that draw and compute; no other thread has it.
  - The first two items are done: the measurements, and the proposal, which is D419.
  - Left: aarch64 after the laptop's reading, the clock (T1575, waits for T1186), and what a game mode is (Q212).
- 2026-12-26T07:16Z blocked: Waits for the Mac area's reading on the laptop (aarch64), and for what a game mode is (Q212), which comes to the owner later. No agent is on it.
- 2026-12-26T07:35Z The laptop's first reading is in, from the Mac area.
  - `preempt=full` helps there too and costs nothing at rest. With the short turn beside it, one load of three meets the target.
  - The likely cause of the rest: on arm64 this kernel ends a thread's turn only at its tick, and that tick is four times as long as on our PCs. On x86_64 the turn ends exactly when it is over.
  - The kernel has a switch for it, so it is tried on the laptop with no build. How it would ship is chosen after that, on the power it takes.
  - `preempt=full` for aarch64 lands after that reading.
- 2026-12-26T07:35Z blocked: Waits for the Mac area's second reading on the laptop (a thread's turn that ends on time, on arm64). What a game mode is (Q212) comes to the owner later.
- 2026-12-26T08:13Z blocked: T1588's landing (the same behaviour on ARM; its builds run now), then the laptop read again with an image from main. The clock on PCs waits for the owner's answer in T1186. What a game mode is (Q212) comes later.
- 2026-12-26T10:17Z unblocked
- 2026-12-26T10:17Z blocked: The laptop is read again with an image from main (run 51930303631, being built). The clock on PCs waits for the owner's answer to T1186.
- 2026-12-26T20:41Z blocked: Left: the clock on PCs, read on the test PC with our own power modes (T1620, on main), and the game mode (T1668, with the owner).
- 2026-12-27T04:53Z checked: What a game mode is, with the desktop's coordinator (Q212), put to the owner
- 2026-12-27T04:53Z unblocked
- 2026-12-27T04:53Z blocked: Left: the clock on PCs, read on the test PC with our own power modes (T1620, on main). The game mode is decided in outline (D441) and goes on as T1955.
- 2026-12-28T11:19Z unblocked
- 2026-12-28T11:19Z done

## Result

The picture stays steady when the computer is busy.
The compositor's drawing thread runs at once when it wakes, through two ordinary settings (D419), and on ARM through a third (T1588). On the test PC no frame is missed under any of the loads tried.
The processor's clock leans to speed in the balanced mode; read on the test PC on 26 December (T1620).
The game mode goes on by itself (D441, T1955).

---
id: T2841
title: Memory guard: count the room on the disk before an app is paused
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-31
updated: 2026-12-31T04:20Z
parent: T2670
---

## Goal

With swap on the disk, many more apps can stay open. The memory guard does not know of that room yet: it pauses an app when little memory is free, whatever the disk could still take.

Measured in T2780 with memory held to 8 GB: 241 apps and pages stayed open with swap on the SSD, and the guard would have paused one at 44.

The hard part is to keep both: an ordinary full day must not pause anything, and a program that fills the memory at once must still be stopped before the computer hangs. How long the computer waits for memory tells the two apart better than how much is free.

## Done when

- [ ] The guard counts what still fits on the disk, and pauses an app only when the computer really stalls or the room is nearly gone
- [ ] With swap on the disk and 8 GB of memory, the measurement of T2780 opens at least 200 apps and pages with the real guard on, and nothing is paused before
- [ ] One program that fills the memory at once is still stopped in time, with and without swap on the disk, as before (spec 32, section 2.2.2)
- [ ] A full disk is not filled further by swap, and the person is told as before

## Log

- 2026-12-31T01:26Z started
- 2026-12-31T01:26Z Coordinator: a first proposal is read. The room on the disk is counted, and apart from it the guard acts when the computer really waits.
  - Open: how one program that fills the memory at once looks with swap on the disk behind it. No figure exists yet, so that is measured before any code.
  - A sign to try: whether the desktop itself has to wait, not only the whole computer. A busy but healthy day and a runaway program may differ there most.
- 2026-12-31T01:28Z Guard proposal revised for swap files (D571): the room counts one figure from the swap service, swap leaves a floor of free disk, and the stall rule stays open until traces exist. Writing the traces of one program filling the memory (four cases, group pressures, a probe in the session); trying them in a hosted VM.
- 2026-12-31T01:48Z The traces of one program filling the memory behave in a hosted VM (1e6d39ae3f on base/idle-apps): systemd-oomd ended the program, a probe in the session kept answering, and everything was put back. The session's own pressure was none on a normal day and clear while the program ran; the test PC run is next.
- 2026-12-31T02:16Z Coordinator: measured on the test PC, with memory limited to 8 GB and swap on its SSD. One program filled memory four times, at 150 and 500 MiB/s, and then came a heavy but healthy day with 234 pages open.
  - The desktop answered all the time in all five. The longest frame was 0.27 s.
  - How long programs wait for memory does not tell the two apart: 22 to 37 % of the worst 20 s with the runaway program, 22 % on the healthy day.
  - Today's rule would have paused an app after 3 to 10 s, and on the healthy day at the 48th page, though nothing was wrong yet.
  - So the proposal is now that the guard looks at the room that is left, in memory and on the disk, and at nothing else.
  - Not measured: the moment when swap itself is full. A limit of our own test ended the program before that. Two more short runs measure it.
- 2026-12-31T02:19Z Guard proposal rewritten from the test PC's traces: room alone, no rule on stall. Those runs never reached a full swap area because of a limit of the measurement's own; two set-ups that go to the true end are written (ca971fa493 on base/idle-apps) and in a dry run.
- 2026-12-31T02:32Z Dry run in a hosted VM of the two set-ups that go to a full swap area: nothing but the filling program was ended, the freeze took 14 ms, and everything was put back. Ready for the test PC.
- 2026-12-31T02:32Z Coordinator: a correction of the proposal. What happens when room is nearly gone stays as the owner decided (D173, D197): all apps are paused, and the person chooses in the dialog what to quit. Only the moment changes at which this happens.
  - The dialog can put the app that grew most lately at the top of its list.
  - Two short runs to a full swap area are going on the test PC now.
- 2026-12-31T02:33Z Guard proposal rewritten: only the trigger changes (room alone); all apps are paused and the person chooses, as decided (D173, D197), and the dialog lists the fastest grower first. No code until the results of the last runs are in.
- 2026-12-31T02:40Z Coordinator: the missing moment is measured on the test PC: one program fills memory and swap to the end, at 500 MiB/s.
  - With the new rule: it acted after 30 s, when 0.8 GB of room was left. The program stood still 1 ms later, and the desktop's longest frame before that was 0.13 s.
  - Without it: the system's last resort ended the program 3.2 s later. Nothing else was ended.
  - 3 s are little time to pause all apps and ask. So the rule will act earlier when room falls fast.
  - The rule is being written now. It only watches at first, as today.
- 2026-12-31T02:45Z Trigger written in the watching guard, on base/memory-room (33e2b92775): room alone, counted to systemd-oomd's line, only where swap is in files; recorded trials replayed as tests; nothing is paused by it. Proposed in spec 32 section 2.2.3, not decided. Unit tests 97 pass, source checks pass.
- 2026-12-31T02:46Z Coordinator: the rule is written on a branch, and only watches. Replayed on the measured runs, it does not fire on the healthy day.
  - With the fast program it would fire 3.3 s before the last resort. That is no earlier than the simple rule, so it is not enough yet. Longer times are being replayed on the same measurements.
  - The last resort acts when 97 % of swap is used, in the images that can pause apps.
- 2026-12-31T02:50Z Replayed 3 to 10 s of fill against rates over 2, 5 and 10 s, plus a synthetic burst.
  - Chosen: 10 s of fill, rate over 10 s (9.3 s before oomd in L, 6.6 s before the freeze in K, ordinary day never short).
  - The guard now reads oomd's SwapUsedLimit from the image. base/memory-room updated, watching only; 98 tests pass.
- 2026-12-31T02:51Z Coordinator: fifteen settings were replayed on the measured runs. The rule now looks 8 s ahead, with the speed taken over the last 10 s.
  - With the fast program it fires 7 s before the last resort, where it was 3 s.
  - It does not fire on the healthy day, nor when a person opens something of 3 GB with 6 GB of room. With 4 GB of room it would.
  - It only watches and writes in the log. How long it takes to pause all apps is measured when swap files exist (T2785).
  - It goes into image 35.
- 2026-12-31T02:53Z Coordinator decided: 8 s of fill, rate over 10 s (7.3 s before oomd in L, 3.6 s before the freeze in K).
  - The watching guard's log line now names room, rate and floor.
  - base/memory-room 8190ce7b0e pushed, for image 35; 98 tests and check-sources pass. MG1 waits for the swap service.
- 2026-12-31T03:24Z MG1 'pushed-out' red on image 34: repeating MG1 on a hosted runner with each push-out write logged.
- 2026-12-31T03:51Z MG1 'pushed-out' reproduced 2 times in 5 rounds on a hosted runner: one 16 MiB write that compressed badly ended an app's push-out.
  - Repaired on base/memory-room 873c9adbbf (judged by eight writes, test fails without it). MG1 rounds with the repair are running.
- 2026-12-31T04:19Z With the repair MG1 passed 6 of 6 rounds on a hosted runner: each pushed to 1 GiB available, enough: true (before: 3 of 5).
  - base/memory-room 873c9adbbf is for image 35; 99 guard tests and check-sources pass.
- 2026-12-31T04:20Z Coordinator: in image 35, whose full run goes since 04:20Z (52900457815).

---
id: T577
title: Menu bar: the first pill of a session appears half a second late
status: in-progress
owner: bar agent
area: kit
created: 2026-12-22
updated: 2026-12-22T21:07Z
---

## Goal

The first time in a session that the bar shows its center pill (Caps Lock), the pill is black on screen about 0.75 to 0.8 s after the key, where every later time takes about 0.2 s (measured on the remote machine with the CPU painter, 2 and 4 CPUs, twenty rounds and one more job, 2026-12-22). A read of the bar's inspect tree during that first appearance took 0.63 s, so the bar's thread was busy.

A person would see it: the first press of Caps Lock answers late.

The cause is not known. The agent's guess, not checked: the session's first shaping or font use for the pill's words.

## Done when

- [ ] The first appearance's time is broken down from a trace (the feed line received, the commit, layout and text, the first frame), and the cause named
- [ ] The first appearance is within a frame or two of the later ones, by warming what is cold at the bar's start or by removing the cost; a check holds it, with its bound argued
- [ ] Checked by the coordinator and on main

## Log

- 2026-12-22T20:49Z started
- 2026-12-22T20:49Z Started remote job 20261222-204908-9cf5 at 674fce9d. It runs three fresh bars on each painter (cpu, gpu), each in a fresh session pinned to 4 CPUs.
  - Per round it records: the feed line received (a trace line patched in for the job only), the batches sent (KIT_TRACE), the pill as drawn (inspect drawn, sampled every 5 ms), and gaps in the bar's answers.
  - Also per round: each thread's CPU time and its state every 5 ms, for the bar and the compositor; the bar's page faults and disk reads; and when the screen turns black.
  - The README note is committed locally and goes out after run 51165580935, so the push cannot cancel it.
- 2026-12-22T20:55Z Trace job 20261222-204908-9cf5: the late first pill is the bar's JS thread. Round 0 on the CPU painter used 725 ms of CPU after the content's batch at 103 ms, against 14-21 ms in the other rounds.
  - Meanwhile the drawing thread drew nothing from 121 to 757 ms.
  - No disk reads or page faults; the compositor was idle.
  - Every round, on both painters, also has a 70 ms frame when the content first shows.
  - Next: V8 tick profile job 20261222-205526-e2ee.
- 2026-12-22T21:01Z The V8 tick-profile job gave nothing: Node refuses --prof in NODE_OPTIONS.
  - The 725 ms thread is node-MainThread, the launcher's isolate; the app's worker spent 5 ms.
  - The replacement profile job (an in-process inspector preload) is ready. The remote machine refuses it: 14 GB free, 15 needed. Told the coordinator.
- 2026-12-22T21:07Z Now blocks T555's landing: on the hosted runner the first pill was still not black 1.8 s after the change (run 51165580935). Asked for: the profile's result, and a diagnosis reading that says whether the runner's case is very late or never.

---
id: T1586
title: Framework: the app in front asks for a fast core while it draws
status: in-progress
owner: t1586-fast-core
area: kit
created: 2026-12-26
updated: 2026-12-26T08:02Z
parent: T1566
---

## Goal

An app's own frame stays inside its time on a computer with slow and fast cores.

The kernel puts a thread that has had little to do on a slow core, at a low speed. The desktop's drawing thread asks for a fast one while it draws (T1513). An app does not ask, so its frames can be drawn at half the speed or less just when a scroll or an animation begins.

The generic kernel takes such a request now, as the laptop's does (T1519).

The rule, settled by the OS and kit coordinators:

- An app asks while one of its windows is the one in front, and gives it back when it no longer is.
- An app behind never asks. It would cost power for something nobody is looking at.
- It asks for the whole of it; half did nothing on one of the two real machines.

It is measured first: what the request gives an app's slowest hundredth of frames at 120 pictures a second, and what it costs in power while the app draws and while it rests. If it gives nothing that can be measured, it is not built.

## Done when

- [ ] What the request gives an app's frames is measured by turns, with and without, on a real machine with two kinds of cores
- [ ] The app in front asks and an app behind does not, held by a check that reads the kernel's own values, also after the window in front changes
- [ ] What the app's threads start (Node's pool, a program) does not have the request
- [ ] Nothing changes for an app where the kernel refuses

## Log

- 2026-12-26T07:25Z assigned: t1586-fast-core
- 2026-12-26T07:25Z started
- 2026-12-26T07:26Z t1586-fast-core: read the code; plan sent to kit-coordinator, waiting for the answer before writing code. Branch kit/t1586-fast-core from origin/main d4b67a5ca.
- 2026-12-26T07:28Z Plan accepted. First the measurement: the request off, for the drawing thread alone and for both threads, by turns, on a screen of 120 pictures a second. Only if it gives something is the rule built in.
- 2026-12-26T07:29Z t1586-fast-core: coordinator said go. Measurement pushed (cd6ff52f4: KIT_FAST_CORE, temporary; bench at 120 Hz, off/drawing/both by turns). Two hosted pack jobs started: gh-51915632006 (arm64), gh-51915640093 (x86_64).
- 2026-12-26T07:51Z t1586-fast-core: measurement packs built and tried for arm64 and x86_64 (gh-51916848415, gh-51916858074: PASS, 9 cases each, under 4 min; kernel values read back in all three modes; screen 120 Hz). Sent to kit-coordinator; waiting for the numbers from a real machine.
- 2026-12-26T07:52Z The measuring packs for both processor types are tried on hosted runners and handed to those who run the real machines. The rule is built in only if the reading shows a gain.
- 2026-12-26T07:57Z Read on one of the two real machines: with the request a frame's slowest hundredth and the way from a change to its batch are both shorter in each scene, and no cost in power is seen with one app in front. Decided: the rule is built in for the drawing and the JavaScript thread. The other machine's reading follows and can still change it.
- 2026-12-26T07:58Z t1586-fast-core: the measurement on real machines is in and the decision is to build it, both threads (kit-coordinator). The bench's 'work' column counted nested steps twice (told to kit-coordinator); frame and change-to-batch figures stand. Building now on origin/kit/joint-cc.
- 2026-12-26T07:58Z Read on the second real machine too: there the gain is several times as large, and every scene comes inside an app's 4 ms. Without the request both threads stay on the small cores nearly all the time.
  - A fault of the bench was found on the way: its sum of a frame's work counted one step's parts twice. The direction of every result stands; the bench and the page are corrected with this task.
- 2026-12-26T08:02Z t1586-fast-core: the rule is built and pushed (bd6ecef21): front.rs, turns.rs, behavior part fast-core; the bench's sum fixed in a commit of its own (f059e2dc2). Hosted job started for build, checks and six put-back faults.

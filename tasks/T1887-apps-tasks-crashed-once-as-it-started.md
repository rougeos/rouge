---
id: T1887
title: Apps: Tasks crashed once as it started, with the desktop alive
status: in-progress
owner: t1887-start-crash
area: kit
created: 2026-12-27
updated: 2026-12-27T02:14Z
parent: T426
---

## Goal

An app of ours does not crash as it starts.

Seen once, in main's run 52030909826 (x86_64, the image of 29d4c7774, the thirty-third desktop), in the test that opens the desktop with its first windows (G7):

- Tasks had started 0.9 s before and had just written "showing" its sample. 36 ms later it ended with a segmentation fault, in a thread named WorkerThread.
- Its window was already known to the desktop and had no picture yet. The demo, started with it, was fine.
- The compositor was alive the whole time, so this is not the case of T1583 or T1522. The session had become active again 0.6 s earlier: the card and the input devices were opened just then.
- The unit does not start Tasks again, so the person would see no window.

The same test passed with the same desktop in the full run before it (52017867956), so it is rare.

## Done when

- [ ] The cause is found, or the start is repeated often enough on both architectures to say how rare it is
- [ ] An app that starts beside another one never crashes in that repeat

## Log

- 2026-12-27T01:14Z assigned: t1887-start-crash
- 2026-12-27T01:14Z Read from the journal: the thread that crashed is the one that runs the app's own JavaScript (Node names a Worker so), not the one that draws. That leaves V8 or our native module, called from it.
  - There is no stack. An agent repeats the start on hosted machines with dumps on, and the image's test is asked to keep one.
- 2026-12-27T01:14Z started
- 2026-12-27T01:17Z Branch kit/t1887-start-crash: a hosted x86_64 loop (Tasks + demo, headless compositor, image's module features with symbols); a preload handler runs gdb on a crashing process since the job cannot keep cores. First trial job started to prove the dump.
- 2026-12-27T01:33Z From the image tests kept so far: the machine log of G7 in about 28 earlier runs (desktop 12 to 32) was searched for the kernel's line about a program that crashed. Only main's run 52030909826 (desktop 33) has it.
  - Run 51929058946 (first attempt, desktop 23) also lost Tasks before its first picture, but with no such line: that program ended by itself, so it is not this crash.
- 2026-12-27T01:37Z Proof done on hosted x86_64 (runs 52036925522, 52038178453): a SIGSEGV sent to the app's WorkerThread gives a gdb stack of every thread with our function names. Four lanes started, 29 min each: idle, two processors busy, four busy loops, glibc malloc checking (52038988060, 52038996087, 52039004692, 52039011759).
  - Seen in the reading: between "showing" and the first render, the app's thread runs git synchronously three times (taskTool in answerWith, createWith, replyWith).
- 2026-12-27T02:14Z First round, hosted x86_64, no crash: 7,898 starts of Tasks and 7,898 of the demo beside it (runs 52038988060 idle 2,258; 52038996087 two processors busy 1,861; 52039004692 four busy loops 1,681; 52039011759 malloc checking 2,098). Every one drew its first frame.
  - Second and last round started: files dropped from the page cache before each start, no git on the path, three more apps starting beside them, V8 collecting far more often.

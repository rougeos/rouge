---
id: T2054
title: Web view: the engine runs in a program of its own
status: in-progress
owner: t2054-engine-program
area: kit
created: 2026-12-27
updated: 2026-12-27T16:52Z
---

## Goal

The engine that draws web pages leaves the app's process, with ready-made builds. It is step 2 of the engine's page (kit/docs/proposals/web-view-engine.md, section 7).

The owner's answer of 2026-12-27 on T1656 settles what it waited for (D255): each app with a page open runs an engine of its own, and it ends soon after the last page closes.

Two things to carry from the start, since our browser is built on the same web view:

- A page's request for the camera, the microphone, the location, notifications or the screen is a message with the site's name and an answer that may come later. In an ordinary app it is refused at first.
- The page's pictures stay the graphics card's own, without a copy (T1660).

Nothing of Chromium is compiled here. If pictures or keys arrive clearly later than in one process, the plan is looked at again before going on.

## Done when

- [ ] The engine runs in a program of its own inside the app's sandbox, on Linux and on macOS, and the app talks to it by messages of ours that name no engine
- [ ] A crash of the engine leaves the app's window and its other pages' state; the page says so and can be loaded again
- [ ] Measured against today's single process: the time from a key and a pointer move to the picture, memory for each app with a page open, and how soon it is given back after the last page closes
- [ ] It is stated who owns a picture at each moment, and a check covers a picture that is given back late or never
- [ ] What a hostile page or a hostile app could do with the messages is written down, and both outside readers have read the program before it merges

## Log

- 2026-12-27T15:32Z assigned: t2054-engine-program
- 2026-12-27T15:40Z Read the brief, the three pages, today's adapter and the surface code. The plan with its six points went to kit-coordinator; no code before the answer.
  - Found on the way: on macOS a port without a name reaches a program started with posix_spawn, and not one started by fork and exec (a plain Python trial on macOS 27.2.1).
  - The renderer does not call back for a picture it never drew, so "picture done" has to come from a guard that is dropped.
- 2026-12-27T15:40Z blocked: Waiting for kit-coordinator's answer on the plan (agentcom message 13700)
- 2026-12-27T15:50Z unblocked: The plan is approved. Pieces a (messages, limits, Linux channel) and b (picture done) come first, each handed in by itself; the measurement before anything on macOS.
- 2026-12-27T15:58Z Piece a is written: the messages, their limits, the account of what was asked for, and the Linux channel (d91f8c574). Its tests and 31 faults put back run as hosted jobs on both processor types.
- 2026-12-27T16:01Z First hosted runs of piece a (gh-52133909199 arm64, gh-52133920393 x86_64): 19 of 20 tests passed on both.
  - The one that failed was the test's own arithmetic (a subtraction below zero), not the ledger. Repaired; both jobs run again, with clippy and the 31 faults.
  - Not judged yet: the test that a graphics card's picture lies in its file. Neither runner has /dev/udmabuf, so it says NOT RUN.
  - Piece b (a frame says when nothing reads it any more) is committed and in its own job, gh-52134114560.
- 2026-12-27T16:15Z Piece a: 20 tests pass on both processor types (gh-52135173409 arm64, gh-52135191045 x86_64), clippy is clean, and 31 of 32 faults put back are caught.
  - The 32nd (a graphics card's picture with too many pixels) had no case of its own; it has one now, in the run that is going.
  - Found while reading it again: a thin picture in long rows could ask the app for 2 GiB. It is limited now, with its case and its fault.
  - Piece b: the backend's 99 tests pass. The proof with the real engine did not run: the job built the compositor without its test hooks, which --headless needs since T1995. Corrected, running again.
  - Piece c is written (the framework's side, and a stand-in engine without Chromium): 866fd4f6e, its first run is going.
- 2026-12-27T16:27Z started
- 2026-12-27T16:27Z Piece c, first full run of its checks (gh-52136507028, gh-52136517406): 9 of 14 pass on both machines.
  - One failure is a real fault, now repaired: an engine that hung at a message sent while the answer to an older question was still awaited was never said to be silent.
  - The other four were the checks' own mistakes and the stand-in's.
  - Piece a: the check of a graphics card's picture takes its buffer from the kernel's virtual card now, which the test container is given; it fails in CI when the card is not there.
  - Runs under way: gh-52137525581, gh-52137538151 (a), gh-52137551464, gh-52137564780 (c), gh-52136019815 (b), gh-52136529134 (d, first run).
- 2026-12-27T16:33Z Piece a is handed in: 20 of 20 tests and 36 of 36 faults on arm64 (gh-52137525581) and x86_64 (gh-52137538151), with a real buffer of the kernel's virtual card.
  - Piece d, first run (gh-52136529134): the real engine works as a program of its own, 12 of 13 checks both ways; the one is the known scale 2 (T1688).
  - After the last page closed, all of the engine's memory is back within 11 s; in one process about 290 MiB stay in use.
  - The gate's measurement runs (gh-52138281707). It also counts the time until our own drawing is submitted now.
  - Correction to the entry before: the real fault stood behind two of the five failures, not one.
- 2026-12-27T16:33Z Piece b is handed in: 99 of 99 of the backend's tests, both of its faults caught (gh-52137881992).
- 2026-12-27T16:40Z Piece c, third run (gh-52137551464 arm64, gh-52137564780 x86_64): 14 of 14 checks pass on both, clippy clean.
  - After an app was killed, quit, exited, or went with its engine hung or stopped, no engine was left, 50 times; the slowest took 3.0 s (a hung one).
  - 19 of 23 faults caught. Of the other four, one was caught and judged wrongly by the job's script; three checks saw too little and are sharpened.
  - Those run again: gh-52139222555, gh-52139246173.
- 2026-12-27T16:52Z The gate is measured (gh-52138281707, no graphics card, 1800 samples a row, old and new in turns).
  - Within the agreed limits: pointer to picture 6.22 to 6.21 ms in the middle, key to picture 6.13 to 5.86, the slowest in a hundred no later.
  - Over them in a second, smaller test: a single input into a page at rest is 1.2 to 1.3 ms later in the middle (30 and 40 samples, twice).
  - On an animated page our own drawing follows the picture 3 to 7 ms later than before. Whether that stays with a card cannot be said on a hosted runner, so a pack for a real machine is made next.
  - The app's side and the native module's part wait for the coordinator's word.

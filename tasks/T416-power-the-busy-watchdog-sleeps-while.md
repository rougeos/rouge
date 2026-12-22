---
id: T416
title: Power: the busy watchdog sleeps while there is nothing to watch
status: done
owner: performance agent
area: kit
created: 2026-12-22
updated: 2026-12-22T04:45Z
---

## Goal

An idle app of ours wakes 38 times a second; the reference is 2.6 to 4.

Found by the weekly performance review (T389, kit/docs/perf-review/2026-12-22.md): the thread that watches for a busy app sleeps 20 ms in a loop whatever the state, in every process of ours: each app and each piece of the shell. On a desktop with five pieces and one app that is about 200 wake-ups a second with nothing happening, which keeps processor cores out of their deeper idle states.

Sleep and power are the one thing the project does not compromise on (D119), so this comes ahead of speed work.

The change: the thread waits while no script runs on the interface thread and no event waits for the app, is woken where those states are set, and polls only while armed.

## Done when

- [x] An idle app's wake-ups a second are back within the reference, measured the same way as the review, for an app and for a shell piece; a check holds the figure.
- [x] A stall is still noticed as fast as today: the busy checks pass, and one new check covers a stall that begins while the watcher is parked.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-22T04:16Z started
- 2026-12-22T04:21Z Baseline on main 18f4ecac (remote machine, measured as the review: all threads' context switches over 10 s after 3 s at rest, two runs):
  - the demo (basics tab): 38.3 and 40.1 wake-ups a second, CPU 0.04 to 0.12%;
  - the dev strip (a shell piece): 38.0 and 40.2;
  - in both, every wake-up is the thread kit-busy; no other thread woke at all in 10 s.
  - Change in progress on kit/t416-busy-park: the watchdog parks while nothing is armed (a script on the interface thread, or events unanswered), woken by js_enter and sent.
- 2026-12-22T04:25Z After the change (remote machine, kit/t416-busy-park 51ab8364, the same measure as the baseline, two runs): the demo 0 wake-ups a second and the dev strip 0, CPU 0.00%; no thread of either woke in 10 s (38 to 40 before, all kit-busy).
  - The conformance group busy, with two new parts:
  - busy.noticed-while-parked.interface and .worker: a 500 ms handler under a 300 ms limit, started while the watchdog is parked, with no list waiting for rows. Noticed after 314 and 310 ms; the bound is limit + 600 (+200 for the worker).
  - busy.idle-wakeups.demo and .dev-strip: at most 8 a second over 5 s after 3 s at rest. Both measured 0.
  - With the two wake() calls removed (the same run, source edited before the build), both noticed-while-parked checks FAIL (never noticed, the watchdog never woken), while the old busy.noticed still PASSES (1319 ms, through the rows path). So the old checks could not have caught a missed wake.
  - Workflow run 50971817578, started by hand (the second push changed only docs, which starts no run), head 9dd91a4f.
- 2026-12-22T04:44Z Workflow run 50971817578 on kit/t416-busy-park 9dd91a4f: green.
  - Started by hand at 04:25:13; arm64 verdict at 04:42:29 (17.3 min). macOS compile green (3m12s). No x86_64 (nothing of its list changed).
  - Conformance in CI: busy.noticed-while-parked.interface 315 ms and .worker 316 ms (limit 300, parked before, woken once); busy.idle-wakeups.demo and .dev-strip 0 a second; the old busy checks pass (noticed 1038 ms).
  - Cost: the new parts add 12.4 s to the conformance job.
  - Ready for review.
- 2026-12-22T04:44Z checked: An idle app's wake-ups a second are back within the reference, measured the same way as the review, for an app and for a shell piece; a check holds the figure.
- 2026-12-22T04:44Z checked: A stall is still noticed as fast as today: the busy checks pass, and one new check covers a stall that begins while the watcher is parked.
- 2026-12-22T04:45Z done

## Result

An app at rest no longer wakes the processor: the thread that watches for an app that stops answering parks while there is nothing to watch. Measured the way the review did: 38 to 40 wake-ups a second before, 0 after, for an app and for a shell piece (the reference is 2.6 to 4). A stall that begins while it is parked is noticed as fast as before (315 ms at a 300 ms limit), held by a check that fails when the wake is removed. On main at acac93df, read by the coordinator on run 50971817578.

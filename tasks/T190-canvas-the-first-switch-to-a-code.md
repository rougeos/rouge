---
id: T190
title: Canvas: the first switch to a code example entry is late (main's conformance fails now and then)
status: done
owner: canvas agent
area: kit
created: 2026-12-18
updated: 2026-12-18T12:45Z
---

## Goal

Main's run 50269128083 (a451ef62, 2026-12-18) failed its arm64 conformance job on canvas.switch: switching to the code example entry SmallApp took 6.49 frames in round 1 (76 switches, median 1.9 frames), on a runner with 3.9 of 4 cores free.

The same check has failed on x86_64 since the morning on another code example entry (LongLists: worst 6.2 and 6.5 frames, runs 50258584269 and 50265376461), where it does not fail the run.

Each branch's own run passed it on arm64, so it is at the edge, and main goes red when it falls on the wrong side. The code example entries are the slow ones: each draws two long colored listings.

## Done when

- [x] Measured: what the first switch to a code example entry spends its time on (the script's work, the commit, layout, text shaping, the first frame), on arm64 and x86_64, against an ordinary entry
- [ ] The switch to a code example entry is inside the check's limit with room to spare on both architectures, by making it cheaper (not by loosening the limit, unless the measurement shows the limit is wrong for a first visit, said with the numbers)
- [ ] Twenty runs of the check in a row on each architecture without a late switch; the workflow run read by the coordinator; landed on main

## Log

- 2026-12-18T10:12Z started
- 2026-12-18T10:16Z Measured on the remote machine (18 cores, idle; 3 runs of 2 rounds each, tests/bench/switch.py on apps/canvas as canvas.switch runs it): nothing late; worst 3.07 frames.
  - The code example pages are the slowest switches: SmallApp 46 ms (React render 23 ms, commit 4 ms, 2497 ops, 199 KB), Table 40 ms (render 24 ms), LongLists 39 ms (commit+apply 17 ms, 875 KB), against 24 to 34 ms for ordinary entries (render 10 to 12 ms).
  - Repeat visits cost the same as first ones (SmallApp r1 2.84 frames, render 25 ms): it is the cost of every visit, not a first-visit cost.
  - Tokenizing is cached at module level already; the render is the elements: one text element per token, a row view per line, each token its own paragraph.
  - Trying: one paragraph per line (inline runs, T169) with colored tokens as runs and plain text bare. Before/after measured pinned to 4 cores (a runner's count).
- 2026-12-18T10:29Z Runners' own numbers (main run 50269128083, first visits):
  - React's render is about the same on runners as on the remote machine (SmallApp 28 to 35 ms, LongLists 24, Table 27 to 37), but the switches take 70 to 100 ms there (LongLists 100 ms arm64, 102 ms x86_64; SmallApp 96 ms arm64):
  - 60 to 75 ms of a heavy switch on a runner is after the JavaScript (applying the batch, our view build, layout, text, painting on the CPU, presenting), against about 20 ms on the remote machine.
  - A CPU profile of the canvas's JavaScript over 68 switches of the code pages: our reconciler's toWire (124 ms) and flush (120 ms, mostly the batch's JSON) lead, then React's development build (jsxDEV, createTask, logComponentRender) and 228 ms of garbage collection;
  - all scale with the number of elements.
  - The code listings are nearly all of a code page's elements: SmallApp's two listings are 237 lines and 970 runs (about 1200 nodes of its 2497 ops at two ops a node); Table 153 lines, 881 runs;
  - LongLists 220 lines, 714 runs. A first try (one paragraph per line, plain text as bare runs) left the node count and the times as they were, and the pictures identical: not kept.
  - Now measuring the native stages with a frame-profile build.
- 2026-12-18T10:43Z Measured where a code page's switch goes, remote machine pinned to 4 cores, 3 runs x 3 visits, medians, with the backend's own counters read at the presented frame:
  - SmallApp 38 ms = JavaScript 18 (render 15) + our batch apply 2.6 + our view build 2.6 (1258 elements) + the renderer's layout, text, paint and presenting 16;
  - Table 36 = 21 + 2.0 + 2.5 + 9;
  - LongLists 34 = 18 + 2.0 + 2.1 + 11. With a code line as one paragraph (tokens as its runs): SmallApp 29 ms (304 elements, view 1.4, renderer 7.8), Table 30 (217, 1.1, 5.5), LongLists 35 (273, 1.2, 6.8; JS noisier);
  - pictures identical. On the runners the renderer's share is the larger part (60 to 75 ms of a heavy switch), so this cuts most there.
  - Committed on kit/t190 (5d74278e, [skip ci]); the first-visit list of the switch check now also prints the view build and elements built (KIT_TRACE_NATIVE).
  - Proof run: a temporary stage runs the switch check 20 times in the conformance job, on arm64 and x86_64 (4afb5b80).
- 2026-12-18T10:59Z Run 50278568079 (kit/t190 at 4afb5b80, arm64 and x86_64): the ordinary conformance passed on both; canvas.switch worst 4.56 frames arm64, 4.15 x86_64 (assistive pass 5.11 and 4.26), no late switch.
  - First visits of the code pages on the runners now: SmallApp 62 ms arm64 / 59 x86_64 (was 96 / 84 on main's run 50269128083), LongLists 60 / 69 (was 100 / 103), Table 56 / 47 (was 84 / 72);
  - the slowest entry is now Panning (63 / 57 ms, 1667 elements, not a code page). The temporary twenty-run stage stopped after its first run: my own grep | head under pipefail, not the check.
  - Fixed and pushed (db3b9a8b); its run is the proof run.
- 2026-12-18T11:36Z Proof run 50281190487 (db3b9a8b): ordinary conformance passed on both (canvas.switch worst 3.86 frames arm64). Twenty switch runs: x86_64 20 of 20 passed;
  - arm64 19 of 20, and my loop cut the verdict lines off, so which check failed in the one run is not known; every arm64 run's slowest first visit was 3.6 to 4.3 frames.
  - Pushed a loop that prints each verdict (to come in the next run).
- 2026-12-18T12:11Z Proof run 50287225641 (kit/t190 at 9a63d3b0), all jobs green: canvas.switch passed 21 times in a row on each architecture (the conformance job's own run, then twenty more), no late switch in any.
  - Worst switch per run: arm64 3.92 to 4.94 frames, median at most 1.54; x86_64 3.22 to 4.52 frames, median at most 1.24; at least 3.9 of 4 cores free throughout.
  - In the run before (50281190487) one of arm64's twenty runs failed and the loop of that run hid its verdict, so its cause is not known; x86_64 had passed twenty of twenty there too.
  - The temporary stage is out again (bdde9a17, [skip ci]);
  - the branch against main is now CodeView.tsx, the switch check's report (run.py, switch.py, reconciler.ts behind KIT_TRACE_NATIVE) and its line in docs/environment.md, and it merges main cleanly.
  - The limit was not touched. Done on my side; ready for the coordinator to read and land.
- 2026-12-18T12:11Z checked: Measured: what the first switch to a code example entry spends its time on (the script's work, the commit, layout, text shaping, the first frame), on arm64 and x86_64, against an ordinary entry
- 2026-12-18T12:12Z Landed on main as 61820d9a (run 50287225641 read: all green, the switch check 21 of 21 on both architectures; merged tree type-checked).
- 2026-12-18T12:29Z The fault showed once more on main before the fix: run 50290849290 on d5215d71, canvas.switch late on SmallApp and Table (6.2 to 6.66 frames). The run on the fix (50292653961) is the one to read.
- 2026-12-18T12:45Z done

## Result

Landed as 61820d9a: a page of code is a paragraph a line (304 elements instead of 1258 for the smallest example), so the first switch to a code example is no longer late; the limit is unchanged.

Main's run 50292653961 on that commit read by the coordinator: all 12 jobs green on both architectures and the macOS compile, the switch check included.

---
id: T073
title: Entry switches: late first visits since the glide landing
status: done
owner: reliability agent
area: kit
created: 2026-12-17
updated: 2026-12-17T07:37Z
---

## Goal

The conformance check canvas.switch (58 switches between canvas entries, the time from the press to the frame that shows the entry) was at a median of 0.76 frames with one late switch (7 frames) on the tree before the landing of 2026-12-17 (c52d592: renderer pin 247f801a5, the freeze fix with its ping and app-gone hook, list D, the glide fix, the Space press).

On the landed tree, four runs: median 2.5 (worst 17 frames, another suite compiling beside it), 0.88 (worst 4, pass), 1.2 (worst 17) and 1.1 (worst 17), the late ones being first visits to an entry (10 to 17 frames), on a machine at a load of about 4 from other agents' runs.

Decide whether the landing made first visits slower or whether it is the machine: run the check on the tree before (a1c909e) and on main, interleaved, at least five runs each under the same load, and compare medians and worst cases.

If it is real, find which commit (the ping and the busy watchdog on the event path are the first suspects; the dev worker's change to which saves are timed is the second) and fix it.

## Done when

- [x] Before and after, interleaved runs, with the numbers.
- [x] If real: the cause and a fix; if not: what makes the check unsteady, and the check made steady.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-17T06:37Z started
- 2026-12-17T06:47Z Two trees in rouge-de-ts (~/t073/a = a1c909e, ~/t073/b = c52d592), each with its own target.
  - Building their native modules, scroll_trace and vinput; the renderer's main crate is compiling for tree a (not a cache hit for this profile), which holds the one-big lock.
  - A/B script: alternating pairs of run.sh --only switch, each pair in one lock slot.
- 2026-12-17T07:03Z A/B done: 6 interleaved pairs of run.sh --only switch, before (a1c909e) and after (c52d592), each pair in one lock slot, order alternating.
  - No difference: all switches median 1.25 (before) vs 1.28 (after) frames, worst 13.0 vs 12.2; first visits median 1.47 vs 1.42, over 4 frames 20 vs 14 of 174.
  - Late switches come in both trees together, when the load is about 10-13 (pairs 1-2: before worst 10.7 and 13.0, after 5.9 and 12.2); at load 4.5-7.6 (pairs 3-6) both pass, worst 3.3-5.3.
  - The late ones are the heavy entries (BigListScreen, BounceLists, BarInsets, TasksScreen, BigListTemplateScreen), with JS render 60-155 ms under load. The landing did not do it; it is the machine.
  - Waiting on the coordinator before changing the check.
- 2026-12-17T07:03Z checked: Before and after, interleaved runs, with the numbers.
- 2026-12-17T07:04Z Finding (not work), first visits from the A/B traces, medians over 12 runs at loads 4.5-13.
  - Ops in the first batch (about two per element created: a create and an append), then JS handler/render/commit/apply ms, then press to presented ms: BounceLists 469 ops, render 52.5, commit 3.1, apply 1.1, 77 ms (4.6 frames);
  - BigListScreen 977 ops, render 35.9, 4.3, 1.2, 59 ms; BigListTemplateScreen 11 ops but 428 KB of records, render 22.7, commit 11.7, apply 7.6, 51 ms;
  - BarInsets 1243 ops, render 12.9, 4.0, 1.8, 47 ms; Bar 1163 ops, 12.5, 3.0, 1.3, 41 ms;
  - Compare 894 ops, 8.7, 4.0, 1.3, 40 ms; Messages 7 ops, 402 KB, 3.7, 8.7, 6.2, 33 ms;
  - TasksScreen 89 ops, render 16.4, 29 ms. Light entries (30-110 ops) take 3-5 ms render, 10-20 ms in all.
  - So the time goes to React's render where an entry renders many elements or heavy components (BounceLists and BigListScreen above all), to encoding and applying the records of template lists,
  - and to the remainder after apply (the renderer's layout and paint of the new tree plus the wait for the frame: 20-28 ms on Bar, BarInsets, Compare and BounceLists).
  - Not profiled further.
- 2026-12-17T07:06Z Commit 4499648 on kit/t073-switch-load (from main e5893f5, not pushed):
  - canvas.switch above 1.0 load per core (higher of start and end, os.cpu_count) prints 'UNJUDGED canvas.switch:
  - not judged (load N on C cores, above 1.0 per core) {...}', counted apart in the last line ('0 failed; 1 not judged: canvas.switch'), exit status unchanged;
  - at or below it the limits are as before; lost or too few switches still FAIL at any load;
  - first visits listed slowest first with render ms and ops.
  - Tried both paths in rouge-de-ts with KIT_SWITCH_MAX_LOAD_PER_CORE (test only): 0.01 gave the UNJUDGED line and exit 0, 100 gave PASS (median 0.93, worst 3.3, load 6.7).
  - T060's kit/tests/ci/summary.py is not on main yet; it needs UNJUDGED in its LINE pattern, a column and the lines verbatim; to be done once T060 lands.
- 2026-12-17T07:06Z checked: If real: the cause and a fix; if not: what makes the check unsteady, and the check made steady.
- 2026-12-17T07:37Z checked: If real: the cause and a fix; if not: what makes the check unsteady, and the check made steady.
- 2026-12-17T07:37Z checked: Checked by the coordinator and on main.
- 2026-12-17T07:37Z done

## Result

The landing did not slow entry switches:
- six interleaved runs of the trees before and after gave medians of 1.25 and 1.28 frames over 348 switches each;
- the check fails only at a load of 10 to 13 on 9 cores, both trees alike.

The check now reports UNJUDGED above a load of one per core (never a pass, counted apart, shown in the CI job summary) and always lists first visits, slowest first.

On main since 2026-12-17 with the workflow; on GitHub's runners it was judged and passed four times (medians 0.83 to 1.09 frames, worst 3.4 to 4.5, loads under 1).

The first-visit cost of heavy entries is its own task.

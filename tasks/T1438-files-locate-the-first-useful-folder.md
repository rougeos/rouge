---
id: T1438
title: Files — Locate the first useful folder listing in the installed startup check
status: done
owner: Files startup agent
area: apps
created: 2026-12-24
updated: 2026-12-25T10:44Z
parent: T117
---

## Goal

The installed x86_64 check in T1423 reported a pending state. The Kit window checks on the same revision report correct rows. Establish what each observation means and how to measure activation to the first populated frame.

Use the existing recordings, the sources at the tested revision and a small local reproduction if needed. Keep the trial off the owner’s display.

## Done when

- [x] Identify whether pending refers to rendering, folder contents or the timing sample. Trace the two measurements to their source. Do not infer a delay from a name alone.
- [x] Report the earliest available evidence for correct rows, the missing observation and a minimal way to collect it. Keep the existing design, thresholds and image unchanged.

## Log

- 2026-12-24T12:18Z started
- 2026-12-24T12:20Z G8 takes the last renderer label in its journal sample. Kit prints pending while the rendering tier is undecided. This says nothing about folder contents.
  - The first-frame trace uses a presentation callback. Kit’s first-rows check separately compares drawn rows with a generated marker and the settled viewport.
- 2026-12-24T12:20Z I traced the renderer label independently in window.rs at 076c9059f and the sampling loop in first-frame-guest.py at 0f501fc3e. Corrected T1423 and the Apps plan. The median recorded for the first frame stands.
- 2026-12-24T12:21Z checked: Identify whether pending refers to rendering, folder contents or the timing sample. Trace the two measurements to their source. Do not infer a delay from a name alone.
- 2026-12-24T12:21Z Replayed the G8 report excerpt and all T703 arm64 frame recordings offline. G8 reports 201.0 vs 200.4 ms after the launcher sets its clock, up 0.30%. None of the 80 timed starts recorded row contents.
  - In T703 the first timestamped presentation already had the expected list and keys on 24 cold starts and 24 reopens. The Apps source tree in 51558020255 matches 076c9059f. Its row checks inspect draws in an existing process.
- 2026-12-24T12:22Z For a separate installed sample, record the generated list and row keys before cold Activate and join them to timestamped presentation feedback by frame sequence. Keep the first presentation even if it is blank.
  - Activate to receipt is an upper bound. Exact time needs a common clock origin. To prove painted visibility, capture row bounds, opacity and labels from the first draw with its renderer sequence. The existing benchmark stays unchanged.
  - Offline replay and source references are in build/t1438. The saved summary reproduced exactly.
- 2026-12-24T12:22Z checked: Report the earliest available evidence for correct rows, the missing observation and a minimal way to collect it. Keep the existing design, thresholds and image unchanged.
- 2026-12-24T12:24Z Replayed the records and verified all four archived checksums. All 48 earlier controlled opens had correct list keys at first presentation. The installed trace has no corresponding observation. T1441 asks Kit for a way to join painted rows to a presented frame.
- 2026-12-24T12:24Z done
- 2026-12-25T10:44Z For Files' first frame: what this task asked for is on main in d177985c8 (T1441). An app of ours started with `KIT_FIRST_ROWS=FILE` writes which rows each of its first frames showed and when the frame reached the screen.
  - How to read it: kit/docs/backend.md, "Which frame first showed the rows".
  - The lines hold the rows' names, so it is for generated folders only.

## Result

Pending describes the renderer choice. The installed first-frame medians stand. None of the 80 timing samples says when the correct rows appeared. A separate generated-folder check can measure that without changing the existing benchmark.

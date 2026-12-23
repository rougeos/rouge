---
id: T589
title: Files — Measure the first visible folder on a cold start and reopen
status: done
owner: Files lifetime agent
area: apps
created: 2026-12-23
updated: 2026-12-23T00:35Z
parent: T117
---

## Goal

Measure from the first window presentation to the first complete, correct folder under the same compositor. Check a normal Home start, a requested subfolder and a reopen after closing the window.

T557 saw a presentation with no rows on main and on the Files branch. Separate any cost this branch adds from work shared with Kit. Keep early close and restart behavior intact.

## Done when

- [x] Compare interleaved main and candidate runs with the same launch conditions. Report missing frames, first correct rows and median and tail delays.
- [x] Identify what Apps can change and send Kit a reproducible example for anything that needs framework work.

## Log

- 2026-12-23T00:32Z started
- 2026-12-23T00:34Z Verified both Files trees and reused their production bundles with matching native and CLI. Measuring 12 rounds in balanced order across main Home, candidate Home and candidate Work. Each round starts a fresh process for each case, closes the window, renames files under Home and Work, gives watches 250 ms, then reopens by CLI in the same process.
  - Captured native drawn keys and Wayland presentation feedback. Inspect reads settled row order after the timing sample. The receipt time from launch includes recorder and polling delays.
- 2026-12-23T00:34Z Twelve interleaved rounds on Linux arm64 Sway with CPU rendering, in each case main Home, candidate Home and candidate Work. All 72 launches had presentation feedback and complete rows. One null presentation time per launch was excluded.
  - Cold first presentations lacked list and row keys in 11/12, 12/12 and 12/12. Median and maximum delay to correct keys were 44.25/51.50, 45.04/45.96 and 45.66/48.64 ms. All 36 reopens after a rename showed the changed listing first.
  - From CLI spawn to receipt of complete presentation feedback the cold median and maximum were 94.40/138.71, 93.21/97.14 and 93.37/100.94 ms. Reopen values were 57.16/85.24, 60.58/94.28 and 68.54/97.99 ms. These include feedback and polling delay.
  - Candidate Home was slower in 6/12 pairs for both cold and reopen receipt times. No consistent extra Home delay. Work has no main equivalent. Apps must retain folder validation and valid launch handling. Main already prepares Home before rendering, so waiting only for a Window claim cannot guarantee rows. Sent Kit the trace and recipe in build/worktrees/apps-files-opens-ea0bda3a/build/t589/README.md.
- 2026-12-23T00:34Z checked: Compare interleaved main and candidate runs with the same launch conditions. Report missing frames, first correct rows and median and tail delays.
- 2026-12-23T00:34Z checked: Identify what Apps can change and send Kit a reproducible example for anything that needs framework work.
- 2026-12-23T00:35Z Coordinator verified the 72 observations against presentation timestamps in the raw traces. The 35 gaps came only on cold starts. Reported to Kit in message 3370 for T590.
  - For reproduction use a26397bb and 120ea7d32 with the same production native build and a private Sway session. Alternate Home and a Work subfolder. Record KIT_SCROLL_RECORD with KIT_SCROLL_RECORD_KEYS for the list and both old and new row IDs.
  - Match drawn keys to the first non-null presentation for each sequence. Close after the first folder, rename the files and reopen after 250 ms. Use inspection only after measuring. This checks row presence and settled order. It does not measure pixel opacity.
- 2026-12-23T00:35Z done

## Result

All 36 reopens showed changed rows on their first confirmed presentation. On 35 of 36 cold starts the first presentation lacked the list. Median time from first presentation to rows was about 45 ms.

The existing Home launch and the Files branch showed the same pattern. Keep folder validation and the current window handling. Kit T590 owns delaying presentation until content is ready.

Measured on Linux arm64 with Sway and CPU rendering. Other compositors, GPUs and installed systemd activation are outside this measurement.

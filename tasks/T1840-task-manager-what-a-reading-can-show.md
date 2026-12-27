---
id: T1840
title: Task Manager — What a reading can show during sign-in
status: done
owner: Task Manager measurement agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:29Z
parent: T961
---

## Goal

OS is preparing a before and after comparison for restoring four apps at sign-in and considering ten. Check whether a Task Manager reading could show the peak memory used while those apps start together.

Use generated counters and the existing reader and controller in a private replay. Separate an app already running without a window from an additional copy. No live account, sign-in, app launches, installed changes or preview edits.

## Done when

- [x] Compare four and ten starts. Include a burst between polls and one spanning a poll, an already running app and a missing gauge. Count what the controller could display and compare with the known simultaneous total.
- [x] Show whether two different peaks can produce the same readings. Give OS a small reproducible comparison and state what still needs measurement on the actual image. Keep generated values distinct from real memory usage.

## Log

- 2026-12-26T23:24Z started
- 2026-12-26T23:25Z Kit samples each unit separately, waits one second after a reading and suppresses unchanged outputs. Task Manager maps memory per app ID. It does not expose a historical peak, a window count or a simultaneous session total.
  - I will drive the unchanged reader code with a generated in-memory counter source and clock and compare the mounted controller to a separate event timeline.
- 2026-12-26T23:26Z Generated peaks of 240 and 400 MiB for four starts produced identical controller readings with an 80 MiB maximum sum. For ten starts, peaks of 600 and 1,000 MiB both gave 200 MiB. Shifting the smaller burst onto a poll recovered it in each case.
  - Sequential reads could also overstate the simultaneous peak. These are constructed examples using the actual reader code and a controlled clock, not image measurements.
- 2026-12-26T23:27Z Two offline replays gave identical results across 16 cases. In the staggered ten-app case separate observed maxima summed to 600 MiB while the generated simultaneous peak was 240. With one preexisting unit, reuse and an additional copy still produced ten rows. A missing gauge on the second unit made the combined row unknown.
  - The replay and measurement advice are in build/t1840. The worker code and mounted controller were real. All clocks and counters were generated. OS still needs an independent measure covering the intended scope and restore interval on the image.
- 2026-12-26T23:27Z checked: Compare four and ten starts. Include a burst between polls and one spanning a poll, an already running app and a missing gauge. Count what the controller could display and compare with the known simultaneous total.
- 2026-12-26T23:27Z checked: Show whether two different peaks can produce the same readings. Give OS a small reproducible comparison and state what still needs measurement on the actual image. Keep generated values distinct from real memory usage.
- 2026-12-26T23:29Z I reran the 16 generated cases and matched all recorded aggregates. OS agreed to use the account’s own high-water reading over the restore interval with a baseline and separate identification of a running Files service.
- 2026-12-26T23:29Z done

## Result

I repeated the 16 comparisons and sent the results to OS and Kit. OS will take a baseline and read the account’s own peak during restore. No actual sign-in cost follows from these generated counters.

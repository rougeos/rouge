---
id: T2044
title: Files — Observe native folder changes and release idle watches on close
status: done
owner: apps-native-folders
area: apps
created: 2026-12-27
updated: 2026-12-27T12:13Z
parent: T2029
---

## Goal

T2029 used generated event spacing. Use native folder notifications on small disposable folders to measure what reaches the current cache during real changes. The session keeps idle watches after a window closes. T2031 will need to release those watches for one disk while keeping Home live.

Compare the current behavior with the T2029 private delay only if this is cheap. Do not touch a real external disk or any personal files.

## Done when

- [x] Measure notifications, spacing and listing reads in a quiet interval and a small burst of edits. Check the final listing with a direct read.
- [x] Stop one cache during activity and confirm its watches drain while the other still gets changes. Record limits, how to replay and what Linux must verify.

## Log

- 2026-12-27T12:11Z started: Measuring real listing reads and native watch events on two disposable folders.
- 2026-12-27T12:12Z The Mac cache rechecks the directory stamp every two seconds while a watch lives. I will count stamp checks separately from listing reads and leave one root idle after unsubscribing.
- 2026-12-27T12:12Z The first 1.5 second deadline expired. In the next run only the first three of six names reached each watcher on main. A second listing caught up. Both folders matched direct reads.
  - Delayed notifications for creating the directories also arrived during the quiet interval. Separating setup from that interval and timing each enumeration.
- 2026-12-27T12:13Z In 2.25 quiet seconds each root made one timestamp check, with no events or listing reads. On main six writes per root produced six native callbacks each, 0 to 0.2 ms apart, and one listing read each. Both matched direct reads.
  - The 40 ms trial saw just one event per root and read twice. Its writes took 1,845 ms against 55 ms on main. The earlier pair reversed the read counts. Keep current scheduling pending comparable Linux measurements.
- 2026-12-27T12:13Z checked: Measure notifications, spacing and listing reads in a quiet interval and a small burst of edits. Check the final listing with a direct read.
- 2026-12-27T12:13Z Unsubscribing left one idle watch. Closing that cache while a listing result was held left zero watches there. The second cache kept one watch, received another event and published the correct rows. The late result did not revive the first cache.
  - Replay with python3 -B build/t2044/run.py. The README and traces cover generated Mac folders only. On Linux check descriptor drainage, missed events and fresh rows on the surviving opening. No product changes.
- 2026-12-27T12:13Z checked: Stop one cache during activity and confirm its watches drain while the other still gets changes. Record limits, how to replay and what Linux must verify.
- 2026-12-27T12:13Z My repeat also closed the idle watch during a held read, with no later work on that root. The other cache published the seventh entry and matched the direct listing. In one run that happened without another native event.
  - Both schedules took one read per six-file burst. On main a delayed folder creation event caused an extra read in each quiet interval. Event timing varied too much to justify the delay.
- 2026-12-27T12:13Z done

## Result

Unsubscribing left one watch active. Closing that folder cache released it even while a read was pending. A late result did not reopen it and the other folder kept updating.

Keep the current schedule. The 40 ms delay had no consistent advantage on the generated Mac folders. T2031 still needs the Linux checks for actual mount removal, handle release and the other drive staying live.

---
id: T1380
title: Settings — Exercise the proposed storage report before the reader lands
status: done
owner: Settings agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:07Z
parent: T1378
---

## Goal

Replay the first T803 account report over generated data and compare the existing Settings calculation and the T1129 proposal. Find which values can be shown without guesses. Identify the smallest controller change needed before Kit supplies the reader.

Use the OS review clarifications in section 9. Keep the report for one account separate from the later app and file readings.

## Done when

- [x] Show whole, partial and unavailable totals, including two unowned folders, equal amounts after a role change, a timed-out reading and service restart. Show that shared space is never counted as guaranteed free.
- [x] Provide reproducible examples, comparison against current behavior and any remaining questions. No user interface or production change.

## Log

- 2026-12-24T10:04Z started
- 2026-12-24T10:05Z Reading the accepted T803 calculation against Settings and T1129. Both models add known growth to free. In the proposal the shared amount also includes free space another open account keeps. I am testing this boundary separately from the known and missing amounts in Other People.
  - The account rows now have distinct keys even if neither row has a user. The reader must also honor a renewed reading time when a heartbeat leaves every total unchanged.
- 2026-12-24T10:07Z All eight generated comparisons passed twice. Run bash build/t1380/replay. On a full 4096 MiB disk, the user could write zero bytes. The other account kept the entire 256 MiB shared pool. Mapping that to growth made both calculations return an unqualified 256 MiB available.
  - Two unowned folders with distinct keys counted separately. The T1129 calculation kept all-unreadable rows, partial zero and whole zero distinct. A same-total replacement erased earlier details, while a deliberate merge retained both private rows.
  - The private reader model expired after 30 seconds, rejected late answers, refreshed the deadline on a heartbeat and cleared the old result on service stop. Kit T1379 still owns real watching and timing. See build/t1380/README.md for the comparison and open details.
- 2026-12-24T10:07Z checked: Show whole, partial and unavailable totals, including two unowned folders, equal amounts after a role change, a timed-out reading and service restart. Show that shared space is never counted as guaranteed free.
- 2026-12-24T10:07Z checked: Provide reproducible examples, comparison against current behavior and any remaining questions. No user interface or production change.
- 2026-12-24T10:07Z Independently reran all eight comparisons against 076c9059f and the T1129 trial. Every recorded value matched. Highlighted the shared floor, renewal at equal totals and the incomplete upper bound to OS and Kit. The watch and timing here were simulated.
- 2026-12-24T10:07Z done

## Result

The proposed readings fit if Settings shows free separately and preserves partial or missing measurements. Both existing calculations would overstate the full-disk example by 256 MiB if shared were treated as growth.

The real reader remains in Kit T1379. T1129 covers adapting the accounting and T802 covers the design.

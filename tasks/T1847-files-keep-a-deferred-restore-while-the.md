---
id: T1847
title: Files — Keep a deferred restore while the desktop reports forgotten windows
status: done
owner: Files recovery agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:45Z
parent: T1678
---

## Goal

T1841 keeps a restore offer while Files waits for an earlier folder request. T1807 tried releasing obsolete window records before Files could hold an offer this way. Put the two together privately. A delayed desktop answer must leave the offered window recoverable.

Use generated windows, the signed Files startup code and the private T1807 comparison. Simulate a local release only for the trial. Keep Q540 open and leave installed data, the preview and product code alone.

## Done when

- [x] Delay the desktop answer across a pending Open, a restore offer and a failed folder lookup. Check when the offer arrives before the query begins as well as during it. Compare a successful Open, a reused placement and a closed temporary window.
- [x] Read the resulting records independently. Include a control that would lose the offer, report the limits of the comparison and give a replay.

## Log

- 2026-12-26T23:40Z started
- 2026-12-26T23:41Z The signed launcher now keeps a deferred offer separately from the folder being opened. I am applying the private T1807 check at its original points, recording all offered IDs before any early return.
  - Kit excludes known IDs when it resolves the query. I will also deliver a restore in the same turn after that reply, before Files can use it, to isolate the Files guard.
- 2026-12-26T23:43Z When the offer preceded the query, Files asked only about the unrelated placement 3. When the offer arrived just after the reply, Kit had already returned 2, 3 and 90. Files kept both offered rows and restored the saved folder at 90.
  - A successful Open took 91. Closing the temporary frame before and during the fallback kept the saved records. The first trials checked all tables again from a fresh process.
- 2026-12-26T23:43Z checked: Delay the desktop answer across a pending Open, a restore offer and a failed folder lookup. Check when the offer arrives before the query begins as well as during it. Compare a successful Open, a reused placement and a closed temporary window.
- 2026-12-26T23:43Z Strict Files types and 10 generated orders passed. Delaying the desktop answer until the fallback read protected the offer whether the query began before or after Restore.
  - Three controls skipped recording offers during Open. Kit still protected both pre-answer orders. Delivering Restore in the same turn after the reply then lost both offered rows, leaving 44 instead of 46 after restart and no browser. Without any simulated local release, all 47 rows survived.
- 2026-12-26T23:43Z Every case reopened the generated database in a separate process and compared all tables, remaining placements, folder paths and transfer states. The private replay documents the generated host and simulated local decisions. Native callback scheduling and Q540 remain open.
- 2026-12-26T23:43Z checked: Read the resulting records independently. Include a control that would lose the offer, report the limits of the comparison and give a replay.
- 2026-12-26T23:45Z I read the comparison and the private patch on 5e39f6fec. I repeated strict checking, the ten orders and all three controls. The fresh readers and traces agreed with the saved run.
  - When Restore arrived after the desktop reply and before Files resumed, recording both placements in Files preserved 46 rows. Without that step only 44 remained.
- 2026-12-26T23:45Z done

## Result

Record every placement in the restore offer before deferring it. That protected both offered windows while Files waited for a folder. A later independent reader found all 47 windows when there was no local decision to release any.

The comparison used a simulated desktop and local release. The installed delivery order and recovery decision in T1678 remain open.

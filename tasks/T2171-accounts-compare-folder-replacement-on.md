---
id: T2171
title: Accounts — Compare folder replacement on the Mac before the combined update
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:05Z
parent: T2154
---

## Goal

One account list check missed an empty folder recreated after removal on the Mac. Six focused repeats passed. Find whether this predates the Files account change.

Use generated folders only. Keep the five second timeout. Report the evidence to Kit before its combined review.

## Done when

- [ ] Compare the old and new readers on the same remove and recreate sequence. Bound the number of runs and record where a change was missed, or how often the case passed.
- [ ] Give Kit the smallest reproducer if found. Separate what a window observes from an explicit read before a Files edit. Keep this diagnostic separate from the language fields.

## Log

- 2026-12-27T19:03Z started
- 2026-12-27T19:04Z Comparing six isolated runs per revision in alternating order with the existing five-second assertions. Then checking folder loss and recovery separately with the generated helper and a held-back notification.
- 2026-12-27T19:04Z Stopped Mac trials at the coordinator’s request. The recorded isolated runs passed once on 927774d97 and twice on 8487180a0. The unchanged sequence expects noService after removal, unknown on empty folder recreation and value on replacement. No timeout was altered.
  - No failure reproduced in these three runs. No separate read probe ran. T2170 baseline already passed the absent or invalid fresh-read check. Kit is following similar missed changes under T2052.
- 2026-12-27T19:05Z Kit observed simultaneous delays reading network, folder cache and account files on this Mac and requested that further work move to T2052. I checked all three recorded runs. No failure repeated.
  - The explicit read test for a missing account file passed in the full baseline. Leave the separate delayed-notification comparison with T2052 and judge the combined branch in hosted jobs.
- 2026-12-27T19:05Z done

## Result

Folded the remaining investigation into Kit T2052 after the same delays affected unrelated file readers. The isolated tests passed once on main and twice on the candidate before the comparison stopped.

These results do not establish the cause of the delay. No timeout changed.

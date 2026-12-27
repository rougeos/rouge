---
id: T2171
title: Accounts — Compare folder replacement on the Mac before the combined update
status: in-progress
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T19:03Z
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

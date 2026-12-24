---
id: T1270
title: Settings — Keep file sizes and disk usage separate when files share space
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T06:05Z
parent: T802
---

## Goal

T1243 measured a file with two names, a clone, history and a large sparse file. OS accepted separate entry identities, a separate file grouping and independently measured totals in T803. Try those through the existing Settings report, with T1129’s coverage cases.

Use the saved generated readings only. Prepare a private model comparison. Do not change the design, decide a service format or infer how much space deletion returns.

## Done when

- [ ] Keep both names, independent copies and clones distinguishable. Show where logical length, the amount referenced by a name and the independent total differ. Compare the existing and candidate reports on the saved T1243 readings.
- [ ] Check missing or partial measurements, a stale entry, repeated IDs, sparse files, and account changes. Preserve valid independent readings, keep the bar honest and leave no earlier account details in the new reading. Identify what still needs OS or design work.

## Log

- 2026-12-24T06:05Z started
- 2026-12-24T06:05Z T803 separates the entry, the file shared by hard links, and the independently measured disk figure. Replaying T1243’s ten saved states with the current Settings calculation and T1129’s account coverage examples. No new storage scans.

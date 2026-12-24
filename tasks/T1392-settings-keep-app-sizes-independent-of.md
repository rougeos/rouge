---
id: T1392
title: Settings — Keep app sizes independent of the disk reading
status: in-progress
owner: Settings storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T10:27Z
parent: T1129
---

## Goal

OS T803 reports the disk separately from a later app list and sizes. T1097 found that a late list could mislabel data as retained after reinstall. Check the two readings together with T1384 and the current Settings app calculation.

Find what a person can still learn when one report is missing or older than the other. Keep this comparison private, without changing the screen or deciding the service format.

## Done when

- [ ] Compare a complete app measurement with older and newer disk readings, a change of role, disappearance of either report, a partial list, an update, removal and reinstall. Include app data larger than the disk reading’s used amount.
- [ ] Give a minimal example and recommend the calculation boundary. Identify which fields need the same reading and what the app service or Kit must provide.

## Log

- 2026-12-24T10:27Z started

---
id: T1430
title: Settings — Follow the same stored app data through removal and reinstall
status: in-progress
owner: Apps storage agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:02Z
parent: T802
---

## Goal

T1418 followed the app’s saved data on a test image. Replay those observations through the reviewed Settings storage calculation and compare which app row the person can trust before and after removal. Check how gaps in either inventory affect the answer.

## Done when

- [ ] Show the reported state of each row at installation, update, removal and reinstall. Distinguish actual observations from any generated input, including sizes and missing inventories.
- [ ] Check for double counting and stale claims. Record the smallest missing information from OS or Kit and any misleading result. Leave design choices open.

## Log

- 2026-12-24T11:59Z assigned: Apps storage agent
- 2026-12-24T12:01Z started
- 2026-12-24T12:02Z Verified the saved T1418 reports. List and account Flatpak counts were 1, 1, 0 and 1. The update kept installation 1 and reinstall of the same second build created installation 2.
  - The app and independent account reader matched five, ten, six and six sample files across the stages. While absent only the account reader ran. There is no measured app total, allocation, savings or retained-data record in these observations.

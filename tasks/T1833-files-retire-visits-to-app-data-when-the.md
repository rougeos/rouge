---
id: T1833
title: Files — Retire visits to app data when the app changes
status: queued
owner: Files actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T23:03Z
parent: T771
---

## Goal

T1829 found that a visit in Forward can return to a generated app folder after the app was removed and reinstalled. Prepare the smallest private correction for the next T771 iteration. Keep the registered preview and main unchanged.

Use the existing generated app record for this sample only. Keep the warning, the two removal choices and ordinary folder history. A stored path or app ID cannot confirm a new record.

## Done when

- [ ] Trace the old and proposed history across Back, removal with data kept, reinstall under the same ID, reset and deletion. Include nested visits and an unrelated app that must retain its history.
- [ ] Give the coordinator a short review patch against b731d06e7 and identify where installation or retained-data evidence would be required for a real app. Leave visual review and behavioral verification with T771.

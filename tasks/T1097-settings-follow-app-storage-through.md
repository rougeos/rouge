---
id: T1097
title: Settings — Follow app storage through removal and reinstall
status: in-progress
owner: Apps delivery agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:05Z
parent: T802
---

## Goal

Settings should explain which app owns space after the program is removed and its data kept. The program list and the storage measurement may finish at different times. Try a reinstall with the same app ID while a previous reading is still on its way.

Use the T831 reader and generated app service answers from the Files trials. Keep the test read-only. Leave the removal action, owner decisions and the actual accounting service separate.

## Done when

- [ ] Compare the report before and after keeping data, a reinstall and removal of a second branch. Include one partial answer. Check active, retained, unmatched, cache and program sizes without counting the same bytes twice.
- [ ] Delay one part of a reading and compare what Files and Settings can conclude. If an outcome is ambiguous, show the smallest pair of histories and what the UI or OS provider would need to keep its answer honest. Keep any platform follow-up with T803.

## Log

- 2026-12-23T23:05Z started
- 2026-12-23T23:05Z Settings accepts a single reading. Its completeness flags cover each program location, but they do not say whether both lists and the app bytes were measured together. Comparing consistent and deliberately mixed readings from generated T1060 examples.

---
id: T1691
title: Tests: a red app test shows why the app ended
status: done
owner: os-coordinator
area: os
created: 2026-12-26
updated: 2026-12-26T14:48Z
parent: T1666
---

## Goal

The report of an image test that opens an app shows why the app ended.

Kit looks for a fault that only the image has (T1666): the Tasks app is sometimes gone between its first moments and its first picture. The report has no journal of the app's unit, and the unit's status is lost once it ends.

## Done when

- [x] The image tests that open an app (G7 first) put the whole journal of the app's unit in the report, systemd's own lines with the exit code or signal included, from the session's start, also when the unit is gone
- [x] The list of core dumps is in the report where the image keeps one
- [x] Kit is told the first commit that has it

## Log

- 2026-12-26T14:48Z checked: The image tests that open an app (G7 first) put the whole journal of the app's unit in the report, systemd's own lines with the exit code or signal included, from the session's start, also when the unit is gone
- 2026-12-26T14:48Z checked: The list of core dumps is in the report where the image keeps one
- 2026-12-26T14:48Z checked: Kit is told the first commit that has it
- 2026-12-26T14:48Z done

## Result

It was there already, made for T863 (b9f75a64c, on main since 2026-12-26): when Tasks or the demo is missing, G7's report has the unit's core dumps, the last lines of its processes, and the manager's own lines with the exit status. The run Kit looked at was older.

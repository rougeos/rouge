---
id: T944
title: Lists: a range of rows, for libraries past 5,000 (after T926)
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T17:34Z
---

## Goal

A list of many thousand rows is given to the framework a range at a time, so that one edit does not read, make and send all of them again.

Not needed yet. With T926's first step, one edit among 3,000 notes is drawn 12 ms after the press (26 before), and among 20,000 after 61 ms (149 before). It comes when an app expects more than about 5,000 rows read again as the person types.

The design is kit/docs/proposals/list-range.md on the branch kit/t926-list-range. The first thing to look at is the frame's own cost, 9.5 ms at 20,000 rows, which a range does not take away: most likely the renderer asks every row's key.

## Done when

- [ ] The frame's own cost for a long list is explained and brought down
- [ ] First, middle and last ranges: the scroll place, the selection by key, a failed save and a jump to an end hold, each with a check
- [ ] Measured at 3,000, 20,000 and 100,000 rows

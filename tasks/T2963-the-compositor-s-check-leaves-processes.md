---
id: T2963
title: The compositor's check leaves processes running after a part
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-31
updated: 2026-12-31T14:29Z
---

## Goal

A whole part of the compositor's check leaves programs running after it has ended, on main's line of work as much as anywhere.

Seen on 2026-12-31, hosted arm64, one part with its four slices run four times in a row in one container: the count of processes named like the compositor, the probe client, the test painter, the speech or sound services or the message bus grew by 2 or 3 after each run and never fell (8 on T2946's branch, 12 on its base, after four). Which programs they are, and which steps leave them, was not looked at.

## Done when

- [ ] Which steps leave which programs is known
- [ ] A part ends with no program of its own running

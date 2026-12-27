---
id: T2165
title: Windows that come back: only those a person has seen
status: in-progress
owner: t2165-seen-windows
area: kit
created: 2026-12-27
updated: 2026-12-27T20:30Z
parent: T426
---

## Goal

After a restart the apps come back that had a window open (D242).

A window that nobody ever saw counts too today: one that is very small, or that opened on a desktop the person did not visit. Its app would start at each sign-in with nobody seeing it.

So a window counts only if it was in sight once, at a size a person can use (50 by 50 points as a start).

## Done when

- [ ] An app comes back after a restart only for a window that was in sight once in the session that ended, at a size a person can use
- [ ] A window on another desktop that the person had seen comes back there as before
- [ ] Seen in the headless check with a window that never was in sight and one that is very small, each red without the rule
- [ ] restoring-apps.md says the rule

## Log

- 2026-12-27T20:24Z assigned: t2165-seen-windows
- 2026-12-27T20:24Z started
- 2026-12-27T20:30Z Built on kit/t2165-seen-windows (101849714): a window counts once it was in sight at 50 by 50 points.
  - Hosted trial gh-52167174937 is running: the restore steps, unit tests, clippy, and seven faults.

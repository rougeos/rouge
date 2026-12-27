---
id: T2165
title: Windows that come back: only those a person has seen
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T18:43Z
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

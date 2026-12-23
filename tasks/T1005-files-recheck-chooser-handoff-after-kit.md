---
id: T1005
title: Files — Recheck chooser handoff after Kit corrected cancellation
status: in-progress
owner: t1005-files-handoff
area: apps
created: 2026-12-23
updated: 2026-12-23T19:58Z
parent: T659
---

## Goal

T966 found an abort signal on a normal Open or Save. Kit changed request completion in T935. Recheck the real Files controller against the revised Kit code with a controlled recipient. Keep the chooser independent of a live desktop.

## Done when

- [ ] Demonstrate the difference between the old and new Kit behavior. Check successful Open and Save, cancellation during a slow choice, a lost caller and teardown with more than one active dialog.
- [ ] Account for every held choice through delivery or release. Report any integration change to Kit. Keep the real bus and installation checks separate.

## Log

- 2026-12-23T19:58Z started: Replaying T966 in new scratch with the same Files source on both sides of Kit’s completion change. The recipient is controlled and no desktop services participate.

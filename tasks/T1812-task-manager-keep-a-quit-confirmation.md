---
id: T1812
title: Task Manager — Keep a quit confirmation tied to the copies the person chose
status: queued
owner: Task Manager actions agent
area: apps
created: 2026-12-26
updated: 2026-12-26T22:24Z
parent: T506
---

## Goal

D541 lets a person choose an app group or one running copy. T1369 found that replacing a copy can leave the whole usage reading unchanged. Check what the caller must keep while a Force Quit warning is open.

Use a private controller with generated launch lists and a recorder. Keep the pending design unchanged. Never send commands to real apps. Kit T1151 owns the desktop checks and actions.

## Done when

- [ ] Exercise both scopes with the same name, count and usage before and after a replacement. Capture the displayed count and chosen launch identifiers. Show that a later copy cannot become a target, including after the last original exits.
- [ ] Check normal Quit, a canceled and a confirmed Force Quit, a partial exit, a refusal, an uncertain outcome and a fresh choice. Record exactly what the caller would send and check for automatic retries.
- [ ] Supply a repeatable trial and a control that exposes the substitution. Separate what the caller can check from what needs T1151. Leave any unresolved behavior explicit.

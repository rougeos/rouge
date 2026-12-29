---
id: T2544
title: Task Manager: wire Quit and Force Quit buttons so actions are not permanently disabled
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T05:01Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Feedback for the task manager: the buttons are permanently disabled.'

Task Manager (T506) shipped read-only in Image 22 with its action buttons left permanently disabled pending ending-an-app support (Q503).

Coordinate with kit-coordinator (which is wiring Quit / Force Quit for running apps in T2501 / T2541 / T2537) and os-coordinator so Task Manager's Quit / Force Quit buttons work for the selected app of the signed-in user (and never show permanently disabled placeholder buttons when an app is selected).

## Done when

- [ ] Selecting a running app in Task Manager enables Quit / Force Quit actions
- [ ] Quit closes the selected app gracefully and Force Quit terminates it (with helper processes), verified on Linux
- [ ] No button in Task Manager is permanently disabled for a valid selected app

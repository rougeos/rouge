---
id: T2544
title: Task Manager: wire Quit and Force Quit buttons so actions are not permanently disabled
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T05:03Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Feedback for the task manager: the buttons are permanently disabled.'

Task Manager (T506) shipped read-only in Image 22 with its action buttons left permanently disabled pending ending-an-app support (Q503).

Coordinate with kit-coordinator (which is wiring Quit / Force Quit for running apps in T2501 / T2541 / T2537) and os-coordinator so Task Manager's Quit / Force Quit buttons work for the selected app of the signed-in user (and never show permanently disabled placeholder buttons when an app is selected).

## Done when

- [ ] Selecting a running app in Task Manager enables Quit / Force Quit actions
- [ ] Quit closes the selected app gracefully and Force Quit terminates it (with helper processes), verified on Linux
- [ ] No button in Task Manager is permanently disabled for a valid selected app

## Log

- 2026-12-29T05:01Z started: Working with Kit on T1151 and OS on the launch boundary. Task Manager must keep a group or one copy selected by the original launch IDs through confirmation.
- 2026-12-29T05:02Z Kit confirmed that Force Quit can already target one original launch. Kit is adding graceful Quit in T1151 so an app can ask about unsaved work.
  - OS confirmed that a portal helper can have its own launch. When individual copies cannot be distinguished, offer the group only and include the original helper launches.
  - Assigned the app and its Linux check separately. Installed verification needs a disposable session with a real service manager.
- 2026-12-29T05:03Z T2412 keeps a launch ID after its original unit exits. Force Quit must use the selected copies’ live unit IDs, including a sandbox that outlives its launcher. Groups with uncertain helper ownership keep only the group action.
- 2026-12-29T05:03Z Preparing a headless Linux check of the shipped Task Manager. I’m tracing how the Kit test helpers identify launches and record desktop requests.

---
id: T2544
title: Task Manager: wire Quit and Force Quit buttons so actions are not permanently disabled
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-29T05:25Z
blocked: Waiting for Kit to verify and integrate the desktop Quit protocol (T1151) with the app, then OS to test actual exits, helpers and two accounts on a containing image (T853).
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Feedback for the task manager: the buttons are permanently disabled.'

Task Manager (T506) shipped read-only in Image 22 with its action buttons left permanently disabled pending ending-an-app support (Q503).

Coordinate with kit-coordinator (which is wiring Quit / Force Quit for running apps in T2501 / T2541 / T2537) and os-coordinator so Task Manager's Quit / Force Quit buttons work for the selected app of the signed-in user (and never show permanently disabled placeholder buttons when an app is selected).

## Done when

- [x] Selecting a running app in Task Manager enables Quit / Force Quit actions
- [ ] Quit closes the selected app gracefully and Force Quit terminates it (with helper processes), verified on Linux
- [x] No button in Task Manager is permanently disabled for a valid selected app

## Log

- 2026-12-29T05:01Z started: Working with Kit on T1151 and OS on the launch boundary. Task Manager must keep a group or one copy selected by the original launch IDs through confirmation.
- 2026-12-29T05:02Z Kit confirmed that Force Quit can already target one original launch. Kit is adding graceful Quit in T1151 so an app can ask about unsaved work.
  - OS confirmed that a portal helper can have its own launch. When individual copies cannot be distinguished, offer the group only and include the original helper launches.
  - Assigned the app and its Linux check separately. Installed verification needs a disposable session with a real service manager.
- 2026-12-29T05:03Z T2412 keeps a launch ID after its original unit exits. Force Quit must use the selected copies’ live unit IDs, including a sandbox that outlives its launcher. Groups with uncertain helper ownership keep only the group action.
- 2026-12-29T05:03Z Preparing a headless Linux check of the shipped Task Manager. I’m tracing how the Kit test helpers identify launches and record desktop requests.
- 2026-12-29T05:04Z Kit reads app totals and copies inside the process. Its fake helper can record Force Quit but cannot replace either reader. The Linux check will isolate generated readings in a test entry and run the app’s own controller and buttons.
- 2026-12-29T05:05Z Kit confirmed the app must pass live unit IDs. A launching unit can exit while its sandbox still has the window. Quit will ask once for the selected copies and Force Quit will address their remaining units. Neither action may pick up a replacement.
- 2026-12-29T05:06Z The live app now supplies Kit’s quit actions from its entry point. The warning stays bound to the original launch and unit IDs, and the canvas still removes only sample data. Adding tests over generated readings and fake actions.
- 2026-12-29T05:08Z The 16 JavaScript tests passed over generated data. A test had overwritten its first fake reply and now selects replies by unit ID. Linux verification and Kit’s final Quit interface remain.
- 2026-12-29T05:09Z Added the ten action messages to the German and Korean catalogs and brought both Korean confirmation questions into the formal style (T2519). Both catalogs passed completeness checks.
  - OS added three installed checks to T853 for the next image containing the change. Hosted fixtures can exercise selection and delivery. A disposable installation must still show a real app and helper exiting while another account keeps running.
- 2026-12-29T05:09Z The headless Task Manager check is ready for a hosted Linux run. Python and JavaScript syntax checks passed.
  - It records the exact Force Quit requests, checks cancellation and stale selections, and expects a visible Quit refusal under Sway.
  - It needs the T1151 interface. Verifying real app exits still needs the desktop and service manager in a disposable session.
- 2026-12-29T05:10Z Added a test that changes which units belong to a group after the warning opens but before the next render. All 17 tests passed, including immediate retries after a refusal. Kit T1151 is still preparing the public function.
- 2026-12-29T05:12Z The 17 app tests pass, including a second deliberate click after a refused Quit and a selection that changes before the next frame. The compositor side of T1151 is on its branch. The type check and hosted run need the Kit client export, requested nine minutes ago.
- 2026-12-29T05:13Z Two surviving sandbox units can share one original launch ID. The group stays actionable without duplicate child rows. Duplicate live unit IDs are rejected. All 17 JavaScript tests passed.
- 2026-12-29T05:14Z The 18th test covers a partial Force Quit. The row stays until the desktop reports an exit, and Task Manager never repeats a request by itself. All 18 passed. Waiting for T1151’s public reply type.
- 2026-12-29T05:15Z Kit sent the per-copy client in 2515e390c5. The current main and the upcoming desktop have conflicting compositor changes. Testing on kit/t2544-app-actions directly above Kit’s branch so the only commit for Kit to pick will be the app itself.
- 2026-12-29T05:15Z Kit’s public Quit function is now available. The app reports a window that stays open without overwriting a later request. All 19 JavaScript tests passed on the integration branch, with generated readings and no live desktop actions.
- 2026-12-29T05:17Z Signed ff2b21834d on kit/t2544-app-actions includes the actions, warnings and feedback if the app stays open. Tests cover a late response after a newer request. All 19 JS tests, six structure checks, types, both 45-message catalogs and both bundles passed locally.
  - Hosted Linux trials 52455170908 and 52455190812 started on Kit 2515e390c5. The generated readings and recording helper check exact requests. T1151 and T853 check the desktop and installed result.
- 2026-12-29T05:21Z Arm64 52455170908 passed all 19 tests and 38 Linux checks. I checked the selected row, the warning for one process with Cancel focused, and the refusal message with actions available again.
  - A replacement with the same memory and process count invalidated the selection. Cancel and Quit sent no forced requests. The test recorded the selected live units without stopping any app. Real exits still need T1151 and T853.
- 2026-12-29T05:25Z x86_64 52455190812 passed the same 19 tests and 38 Linux checks. All 38 results match arm64, as do the selection, warning and refusal pictures. Both actions work for selected groups and individual copies and become available again after a refusal.
  - Sent ff2b21834d to Kit for integration after T1151. The recording helper verifies requests only. Check real exits with OS in T853.
- 2026-12-29T05:25Z checked: Selecting a running app in Task Manager enables Quit / Force Quit actions
- 2026-12-29T05:25Z checked: No button in Task Manager is permanently disabled for a valid selected app
- 2026-12-29T05:25Z blocked: Waiting for Kit to verify and integrate the desktop Quit protocol (T1151) with the app, then OS to test actual exits, helpers and two accounts on a containing image (T853).
- 2026-12-29T05:25Z OS confirmed T853 will cover Quit with a helper, Force Quit on an unresponsive app and a second signed-in person whose apps must stay untouched. The installed check follows the image that includes both T1151 and T2544.

---
id: T2868
title: Settings — Turn on Developer Mode and open the first environment in Terminal
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T05:16Z
parent: T498
---

## Goal

Let an administrator turn on Developer Mode for their own account in Settings. The first environment should then appear in Terminal without using the command line (D420, T507, T2866, T2867).

Use the existing account service and Kit controls (T2352, T2458). Explain that turning the mode off stops running sessions and keeps folders. Environment management and editor links are separate.

## Done when

- [ ] Review the switch, password step and stop warning with the owner. Show it only for the current administrator when the service offers the change. Keep unknown state distinct from Off.
- [ ] Use the protected password field when enabling. Check cancellation, refusal, unavailable service, an uncertain reply and permission changes. Reread the account before displaying a new state.
- [ ] On the installed arm64 and x86_64 images, turn on Developer Mode, open the first environment in Terminal and verify the choice after sign-in. Confirm what stops and what remains when it is turned off.

## Log

- 2026-12-31T05:16Z started: The account switch and the framework calls are on main. Settings still lacks the switch. Inspecting the existing password controls and preparing a design on generated data.

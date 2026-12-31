---
id: T2868
title: Settings — Turn on Developer Mode and open the first environment in Terminal
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2026-12-31T10:11Z
blocked: Does the Developer Mode switch belong in Settings → General, and is the warning clear when you turn it off? In the preview you’re an administrator. The password prompt is just an example and accepts no input. Turning it off stops your running development tools and keeps your project folders.
waiting: the owner
parent: T498
preview: canvas kit/t2868-developer-mode: Apps/Settings/Developer Mode; Apps/Settings/Developer Mode password; Apps/Settings/Developer Mode on; Apps/Settings/Developer Mode stop warning; Apps/Settings/Developer Mode standard account; Apps/Settings/Developer Mode account unavailable
priority: high
---

## Goal

Let an administrator turn on Developer Mode for their own account in Settings. The first environment should then appear in Terminal without using the command line (D420, T507, T2866, T2867).

Use the existing account service and Kit controls (T2352, T2458). Explain that turning the mode off stops running sessions and keeps folders. Environment management and editor links are separate.

## Thread

- 2026-12-31T05:25Z agent, iteration 1: Does Developer Mode belong in General, and does the warning make clear what stops when you turn it off?
  - Try the switch, then choose Turn On without typing a password. Switch it off to see the warning. Cancel keeps your sessions running.
  - This preview changes sample data only. A standard account has no switch. The real setting will let an administrator set up their own first environment with Projects, then open Terminal.

## Done when

- [ ] Review the switch, password step and stop warning with the owner. Show it only for the current administrator when the service offers the change. Keep unknown state distinct from Off.
- [ ] Use the protected password field when enabling. Check cancellation, refusal, unavailable service, an uncertain reply and permission changes. Reread the account before displaying a new state.
- [ ] On the installed arm64 and x86_64 images, turn on Developer Mode, open the first environment in Terminal and verify the choice after sign-in. Confirm what stops and what remains when it is turned off.

## Log

- 2026-12-31T05:16Z started: The account switch and the framework calls are on main. Settings still lacks the switch. Inspecting the existing password controls and preparing a design on generated data.
- 2026-12-31T05:18Z Settings already has General with a switch for reopening apps. I’ll try a Developer Mode section there, visible only to an eligible administrator. Terminal can then name a short route through Settings.
  - The account record has hasDevMode and setDevMode. The calls are turnOnDevMode with a protected field and turnOffDevMode without one. Created kit/t2868-developer-mode at 17e4bad8fc. Its offline dependency check passed.
- 2026-12-31T05:22Z Kit’s account reader distinguishes an unknown list from an account without this option. The preview will omit the switch in both cases, with an unavailable notice only for an unknown account.
  - Using the real General page with sample data. The protected password field will be disabled so Turn On can be tried without typing anything.
- 2026-12-31T05:23Z The focused TypeScript check passed. General renders in light and dark with the real Apps row above Developer Mode. The snapshot command timed out on the next entry, so I’m isolating the password dialog.
- 2026-12-31T05:24Z Kit’s Preview wrapper keeps the dialogs inside the sample pane. All six entries now render in light and dark, including both dialogs and the unknown and standard account cases.
- 2026-12-31T05:25Z Signed local commit c9ebf8ddfa on kit/t2868-developer-mode. All six entries passed a final off-screen render in light and dark, and the scoped TypeScript check passed.
  - The preview simulates both choices and accepts no password. Cancel is the default when turning off. No live services, behavior tests, push or CI during the design round.
- 2026-12-31T05:25Z preview: canvas kit/t2868-developer-mode: Apps/Settings/Developer Mode; Apps/Settings/Developer Mode password; Apps/Settings/Developer Mode on; Apps/Settings/Developer Mode stop warning; Apps/Settings/Developer Mode standard account; Apps/Settings/Developer Mode account unavailable
- 2026-12-31T05:25Z Reviewed the General pane, both dialogs, the enabled state and the unavailable and standard accounts. The password field is disabled in the example. When connecting the app, declare its canvas dependency directly and remove the preview hint from the live password dialog.
- 2026-12-31T05:25Z blocked: Waiting for the owner to review the Developer Mode switch in General, the password step and the stop warning. OS is working on first-environment creation in T2867.
- 2026-12-31T07:05Z blocked: Does the Developer Mode switch belong in Settings → General, and is the warning clear when you turn it off? In the preview you’re an administrator. The password prompt is just an example and accepts no input. Turning it off stops your running development tools and keeps your project folders.
- 2026-12-31T10:11Z priority: high

---
id: T2868
title: Settings — Turn on Developer Mode and open the first environment in Terminal
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-31
updated: 2027-01-01T16:12Z
blocked: Waiting for image 38 on both processors. Turn on Developer Mode, open Development in Terminal, sign in again, turn it off and check stopped sessions, retained folders and startup retry with T2867 and T2866.
parent: T498
preview: canvas kit/t2868-developer-mode: Apps/Settings/Developer Mode; Apps/Settings/Developer Mode password; Apps/Settings/Developer Mode on; Apps/Settings/Developer Mode stop warning; Apps/Settings/Developer Mode standard account
priority: high
---

## Goal

Let an administrator turn on Developer Mode for their own account in Settings. The first environment should then appear in Terminal without using the command line (D420, T507, T2866, T2867).

Use the existing account service and Kit controls (T2352, T2458). Explain that turning the mode off stops running sessions and keeps folders. Environment management and editor links are separate.

## Thread

- 2026-12-31T05:25Z agent, iteration 1: Does Developer Mode belong in General, and does the warning make clear what stops when you turn it off?
  - Try the switch, then choose Turn On without typing a password. Switch it off to see the warning. Cancel keeps your sessions running.
  - This preview changes sample data only. A standard account has no switch. The real setting will let an administrator set up their own first environment with Projects, then open Terminal.
- 2026-12-31T11:10Z owner: Where is this page supposed to be in the settings. We don't have general. In Account maybe? (Since it's just for you).
  - And yes that works, but let's try to keep explanations to one line.
  - What does account unavailable even mean? I don't think we should plan for that case... the settings shouldn't even open if the account can't be read.
- 2026-12-31T11:14Z agent, state: seen
- 2026-12-31T11:14Z agent, state: I put it in General by mistake. I’ll try Account since the switch is yours alone. “Account unavailable” meant Settings couldn’t read your account. I’ll remove that screen and shorten the explanations.
- 2026-12-31T11:17Z agent, iteration 2: Does Developer Mode fit in Account, and is it clear what turning it off will stop?
  - Try switching it on, then off. Turn On works without a password in this example. Only administrators see the switch. The preview changes no account settings.
- 2026-12-31T11:50Z owner: Yes, that good.
  - Even for admins, let's have a dialog that warns of only doing this if they know what they're doing.
- 2026-12-31T12:00Z agent, state: seen
- 2026-12-31T12:00Z agent, state: I’ll put that warning in the dialog where an administrator turns on Developer Mode. Cancel will leave it off.
- 2026-12-31T12:02Z agent, iteration 3: Is the warning clear enough before you turn on Developer Mode?
  - In Account, turn on Developer Mode. The same dialog that asks for your password now warns that commands can change or delete your project files. Cancel leaves the switch off.
  - The password field is disabled in this preview. Nothing on your account changes.
- 2026-12-31T12:04Z owner: Yeah that works. Ship it.
- 2026-12-31T12:07Z agent, state: seen
- 2026-12-31T12:07Z agent: I’ll keep the Account switch and the warning as shown and verify the real password step with the account service.

## Done when

- [x] Review the switch, password step and stop warning with the owner. Show it only for the current administrator when the service offers the change. Keep unknown state distinct from Off.
- [x] Use the protected password field when enabling. Check cancellation, refusal, unavailable service, an uncertain reply and permission changes. Reread the account before displaying a new state.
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
- 2026-12-31T11:14Z unblocked
- 2026-12-31T11:14Z The owner, 2026-12-31, on the latest preview
  - Where is this page supposed to be in the settings. We don't have general. In Account maybe? (Since it's just for you).
  - And yes that works, but let's try to keep explanations to one line.
  - What does account unavailable even mean? I don't think we should plan for that case... the settings shouldn't even open if the account can't be read.
- 2026-12-31T11:15Z This branch has a Password page but no Account page. The sample will show the account type above the switch so the standard account example is clear. The live Settings pages stay unchanged.
- 2026-12-31T11:16Z The five Account examples rendered in light and dark. The Settings type check passed.
  - Each explanation fits on one line. The warning gives one line each to stopping sessions, linked apps losing access and keeping folders.
  - The password field stays disabled. The switch changes only sample data. The unreadable account example is gone.
- 2026-12-31T11:17Z preview: canvas kit/t2868-developer-mode: Apps/Settings/Developer Mode; Apps/Settings/Developer Mode password; Apps/Settings/Developer Mode on; Apps/Settings/Developer Mode stop warning; Apps/Settings/Developer Mode standard account
- 2026-12-31T11:17Z I inspected Account and the warning at 98cc35dc4e on kit/t2868-developer-mode. An unreadable account is no longer a separate sample. At startup, establish the current account before showing Settings. A standard account does not offer the switch.
- 2026-12-31T11:17Z blocked: Does Developer Mode fit in Account, and is it clear what turning it off will stop?
- 2026-12-31T12:00Z unblocked
- 2026-12-31T12:00Z The owner, 2026-12-31, on iteration 2
  - Yes, that good.
  - Even for admins, let's have a dialog that warns of only doing this if they know what they're doing.
- 2026-12-31T12:01Z The Turn On dialog now asks administrators to proceed only if they understand their commands. It explains that commands can change or delete project files. The preview still accepts no password.
- 2026-12-31T12:02Z I inspected the Turn On dialog at a93e4bd9a9 in light and dark. The warning and the consequence each fit on one line. Cancel and Turn On are unchanged. The password field stays disabled in the sample. The Settings type check and all five entries at 1× and 2× passed. No setting changed.
- 2026-12-31T12:02Z blocked: Is the warning clear enough before you turn on Developer Mode? In Account, try the switch and read the warning above the password field.
- 2026-12-31T12:07Z unblocked
- 2026-12-31T12:07Z The owner, 2026-12-31, on iteration 3
  - Yeah that works. Ship it.
- 2026-12-31T12:07Z Approved design at a93e4bd9a9 on kit/t2868-developer-mode. Account shows the switch for an eligible administrator. Keep the two-line warning and the stop warning. Remove the preview note and enable protected entry. Preparing the live path from main for desktop 87. Verify permissions and account revision before acting.
- 2026-12-31T12:08Z The Linux Password check searches for Account. Updating it to cover the new route and keeping the protected Developer Mode checks on disposable test accounts.
- 2026-12-31T12:08Z Settings opens from links and the existing Linux checks use it without the accounts service. Kit needs a live watch before it can read the account.
  - I’ll start that watch at launch and offer Account only with a signed-in record. Other pages will still work if the service is missing.
- 2026-12-31T12:09Z The account service rereads its list after each change, but may return before the reading finishes. The window will keep a pending request across page changes and check the list before allowing another change.
- 2026-12-31T12:10Z The live switch and both dialogs now use the approved warnings. Kit takes the protected password after the press, so the field stays mounted through submission. Check Again only reads the account.
- 2026-12-31T12:10Z Run the account read in parallel with restoring the window. Kit confirmed that the installed desktop can offer Try Again when the process ends before opening its first window. Wait up to three seconds for the account on this desktop. Elsewhere, an explicit absence of the account service allows the host to open the remaining pages.
  - An unavailable account at startup also affects access to other Settings pages such as Wi-Fi and sound. Keep an already open window if the service restarts. Recheck permissions before submitting.
- 2026-12-31T12:10Z Kit places no time limit on an account change. Hide dismisses the pending dialog without sending a second request or claiming cancellation. The switch stays disabled while the window waits.
- 2026-12-31T12:11Z Added checks for startup, saved Account navigation, invalidated confirmations and delayed or lost replies. The isolated Linux check uses the existing test socket to verify the protected Turn On request and both cancellations.
- 2026-12-31T12:11Z Account is in the sidebar and search, with Password and existing links preserved. The page shows the signed-in account type. A later read failure leaves Check Again and hides the switch.
  - At launch on the desktop, Settings waits up to three seconds for the signed-in account alongside window restoration. An unreadable account ends startup before a window opens. Standalone hosts can still open Settings when Kit reports no service.
  - Reviewed the route and startup handoff against the service reader and existing checks. The coordinator runs the checks.
- 2026-12-31T12:11Z The coordinator reported 31 passing tests in the initial focused run. Added a check that Hide clears the field, leaves the existing request active and prevents a second request after leaving and reopening Account.
- 2026-12-31T12:21Z checked: Review the switch, password step and stop warning with the owner. Show it only for the current administrator when the service offers the change. Keep unknown state distinct from Off.
- 2026-12-31T12:21Z I reviewed the approved design against the Account page, protected field and service calls at efae23131c. All 132 local Settings tests passed, including the last pending request and Hide case. Type, structure and catalog checks passed. The bundle built without warnings.
  - Published with the first setup panel on kit/t2868-account at 181236e0cf for desktop 87. It combines cleanly with the current desktop 86 branch. Linux trials 52963437339 and 52963444134 include the protected field and both dialogs against a disposable account.
- 2026-12-31T12:23Z checked: Use the protected password field when enabling. Check cancellation, refusal, unavailable service, an uncertain reply and permission changes. Reread the account before displaying a new state.
- 2026-12-31T12:23Z I read the two successful Linux trials at 181236e0cf. On arm64 and x86_64 the same bundle passed 132 Settings tests and 134 behavior checks. The running app used the native protected field and a disposable account. Cancel cleared the field. Hide kept one request pending. The switch changed after the new reading. The stop warning could be canceled. Standard accounts had no switch.
  - Sent the branch to Kit for desktop 87. The real installed account service, launch failure and retry, first environment in Terminal and effects of turning off still need verification.
- 2026-12-31T12:23Z blocked: Waiting for Kit to integrate the Account page in desktop 87. Check the real first environment, sign-in, stopping and startup retry with T2867 and T2866 on both processors.
- 2026-12-31T13:10Z blocked: Kit included Account and Developer Mode in the desktop 87 branch at 9f10333ff8. Waiting for the combined checks and an installed image. Check the first environment, sign-in, stopping and startup retry with T2867 and T2866 on both processors.
- 2026-12-31T20:01Z I verified that desktop 87 landed on main at 8c1d063d72 with the checked Settings tree. Both combined runs passed. Account and the Developer Mode switch can be tested with Terminal on image 38.
- 2026-12-31T20:01Z blocked: Waiting for image 38 on both processors. Turn on Developer Mode, open Development in Terminal, sign in again, turn it off and check stopped sessions, retained folders and startup retry with T2867 and T2866.
- 2027-01-01T15:15Z Image 40, x86_64 (run 53154104640): Developer Mode on, a shell in Development opens in files/Projects, both still so after sign-out and sign-in; turning it off ends a running command and the engine and keeps the folder and its files; on again the same environment is back. The arm64 half of the last line is not seen on an installed image.
- 2027-01-01T16:12Z Image 40, x86_64 (53154104640): the first environment opens in Terminal by itself, signing in and turning off work.
  - When Developer Mode is turned off under an open shell, the screen says that it is off, while the bar below says “Connection lost. Refresh to check whether the shell is still running.” Two words for one thing; for the round of T2987, which has the better words for a lost connection.

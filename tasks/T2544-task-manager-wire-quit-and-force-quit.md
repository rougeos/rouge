---
id: T2544
title: Task Manager: wire Quit and Force Quit buttons so actions are not permanently disabled
status: done
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-31T08:46Z
---

## Goal

Owner feedback from testing Station01 (2026-12-28): 'Feedback for the task manager: the buttons are permanently disabled.'

Task Manager (T506) shipped read-only in Image 22 with its action buttons left permanently disabled pending ending-an-app support (Q503).

Coordinate with kit-coordinator (which is wiring Quit / Force Quit for running apps in T2501 / T2541 / T2537) and os-coordinator so Task Manager's Quit / Force Quit buttons work for the selected app of the signed-in user (and never show permanently disabled placeholder buttons when an app is selected).

## Done when

- [x] Selecting a running app in Task Manager enables Quit / Force Quit actions
- [x] Quit closes the selected app gracefully and Force Quit terminates it (with helper processes), verified on Linux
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
- 2026-12-29T06:16Z Reviewed Kit’s revised quit interface at 2d85fc9b65 against ff2b21834d. It still accepts the live unit IDs and keeps replies separate for each request.
  - The existing tests cover a late reply and an app with no open window. Neither triggers Force Quit. That action requires a separate press and confirmation.
  - The combined desktop check and the installed exits in T853 are still pending.
- 2026-12-29T07:15Z Joined into the 70th build behind T1151, unchanged. Its 19 tests pass on the joined tree.
- 2026-12-29T07:36Z Compared the entire Task Manager tree from ff2b21834d with Kit 70 at be59a1056f. They match. Kit reports 19 passing app tests. Full checks and installed exits are pending.
  - T1151 found that an X11 window can be visible while Quit returns noWindow. The current message claims the app has no window and suggests Force Quit. Report that Task Manager could not ask the app to quit. Preserve the separate confirmation for Force Quit.
- 2026-12-29T07:36Z unblocked: The X11 trial in T1151 gives a concrete case for the Quit message while the joint runs proceed.
- 2026-12-29T07:36Z started: Correcting the message and its regression test without changing the desktop action or the running Kit 70 build.
- 2026-12-29T07:37Z The new regression failed on the existing noWindow message. The other 18 tests passed. It checks the named app, rules out a claim about open windows and a Force Quit suggestion, and keeps the existing checks for zero forced requests and no automatic dialog.
- 2026-12-29T07:38Z Sent 1f8995f809 on kit/t2544-app-actions to Kit for the next joint batch. Task Manager now reports that it couldn’t ask the app to quit. The message no longer recommends Force Quit. The actions and confirmation are unchanged.
  - The regression now passes. All 19 Task Manager tests, types, six structure checks and the production bundle passed locally. Both catalogs have 45 draft messages with none missing, broken or stale. This correction is separate from the running desktop 70 checks.
- 2026-12-29T07:38Z blocked: Waiting for the combined desktop checks, the wording correction in the next batch and installed tests with OS T853. Verify actual app and helper exits, a visible X11 window and isolation between accounts.
- 2026-12-29T07:41Z Kit included 1f8995f809 in the desktop 70 candidate sooner than expected. Compared the Task Manager tree at fa5251d687. It matches the checked correction exactly.
- 2026-12-29T07:41Z blocked: Waiting for the full desktop 70 results and the installed app and helper checks with OS T853. Include an X11 window and a second signed-in person.
- 2026-12-29T09:52Z On main with the 70th build (321a7949e8), green in its checks. It stays open until it is seen on the test PC with image 26.
- 2026-12-29T09:55Z Desktop 70 landed at 321a7949e8 with e73b9fd36e and 4c31c908c9. Task Manager matches the tested bd4afefdff candidate.
- 2026-12-29T09:55Z blocked: Waiting for image 26 to check actual exits with OS T853, including a helper, a visible X11 window and a second signed-in person.
- 2026-12-29T14:19Z blocked: Waiting for image 27 with desktop 71 to check actual exits with OS T853, including a helper, a visible X11 window and a second signed-in person.
- 2026-12-29T18:15Z Image 28 pins Task Manager at 5d1470103d. Its source matches the reviewed desktop 70 version. It includes the actions wired to the two buttons and the desktop Quit request from T1151. Told OS that the version needed for the T853 checks is now on main.
- 2026-12-29T18:15Z blocked: Waiting for image 28 on the test PC. Verify Quit with a helper, Force Quit with an unresponsive app, the result for a visible X11 window and isolation from a second account (T853).
- 2026-12-29T18:15Z blocked: OS started T853 on the image 28 virtual machine. Await the helper, unresponsive app, second account and X11 results. The test PC still awaits publication.
- 2026-12-29T19:23Z Reviewed T853 on image 28, hosted x86_64. Force Quit ended a hung app, removed a helper with its app and left a second copy and another account’s app running. When the launch set changed under the warning, the warning closed without acting.
  - Quit reached none of the visible apps. T2648 reports that the session manager omitted the marker the compositor looks for on 25 of 25 units. The unsaved document never received a Quit request. No X11 window opened.
- 2026-12-29T19:23Z blocked: Waiting for Kit T2648 and an installed retry with OS. Check a built-in app, one of two copies, a helper and a document with unsaved changes. Try Cancel, then Save. A visible X11 window needs T919.
- 2026-12-29T19:34Z OS confirmed the installed retry will check the selected row ID before acting. The trial will include Cancel, then Save, one of two copies and a helper after T2648.
- 2026-12-29T19:44Z The Task Manager sorting repair landed at 12143bf955. Both hosted checks kept the selected target while its displayed reading changed. OS has the commit for the installed Quit retry. This leaves the desktop repair in T2648 open.
- 2026-12-29T19:47Z Desktop 76 includes the sorting and Quit repairs together. Kit reports 82 checks passing with the session manager’s launch link on both architectures, with 12 failing when the compositor looked for the wrong name. The OS trial on an installed image remains open.
- 2026-12-29T19:50Z OS saw VLC play a clip in a window on the T919 branch at f727c68883. Both outside reviews and the full run are pending. This trial covered opening the window only.
  - Asked OS to check the selected copy, delivery of Quit and Task Manager’s message when an image has both T919 and T2648. The other Quit checks can proceed as soon as T2648 is on an image.
- 2026-12-29T20:11Z OS will retry Quit together with T506 and T2649 on the first image with desktop 76. The earliest is image 31. The VLC case joins that trial if T919 is in the image.
- 2026-12-29T20:47Z I reviewed the arm64 VM pictures, window trees, compositor log and launch IDs in T853. The image’s compositor refused Quit on Settings. Replacing only the compositor with 74b536e688 from run 52605515933 let Settings and Calculator close. Of two Calculators, only the selected launch ended.
  - Text Editor showed Save Changes. Cancel kept the words. A second Quit and Discard closed it. Calculator’s helper stayed after ordinary Quit, and Task Manager reported remaining processes. The stopped app closed on resuming. A separate Force Quit ended the stopped copy after confirmation.
  - I also checked the earlier x86_64 process list. Force Quit removed both Calculator scopes including the helper, leaving the other six units. These Linux checks used different builds. Save and a clean install of the combined desktop still need verification.
- 2026-12-29T20:47Z checked: Quit closes the selected app gracefully and Force Quit terminates it (with helper processes), verified on Linux
- 2026-12-29T20:47Z After 35 seconds an unresponsive Calculator had a spinner, but Task Manager said it might be saving. The current reply says only that the window stayed open. Kit T2656 will report responsiveness per copy. Keep Force Quit a separate choice and clear an outdated message on recovery.
- 2026-12-29T20:47Z blocked: Waiting for the first installed image with desktop 76. Check Quit on both architectures from sign-in, one of two copies, helpers and unsaved work. Cancel, then Save and reopen the file. The visible X11 case needs T919.
- 2026-12-29T21:46Z unblocked: Kit’s T2656 branch now reports whether each copy still answers. Updating Task Manager in the same desktop 77 build. The installed desktop 76 check remains open.
- 2026-12-29T21:48Z Added Task Manager screen tests for a hang reported before Quit returns, recovery, mixed replies, a hung copy exiting, an older desktop and stale replies. The tests check that Force Quit stays a separate choice. The coordinator will run them with the app change.
- 2026-12-29T21:48Z Ran the new Task Manager screen tests against the old controller on Kit’s e19f9b9f9e. Three cases failed. A hung copy, a group with a hung copy and a desktop that gave no answer all suggested the app might be saving.
- 2026-12-29T21:51Z Pushed kit/t2544-kept at ca70e4c5b0 on e19f9b9f9e for Kit’s desktop 77. Each original copy keeps its latest reply. A hung copy points to Force Quit. Recovery, exit and an unknown reply each update the notice. Force Quit still requires a press and confirmation.
  - All 24 app tests and 6 component structure checks passed locally. Types and the production bundle passed. German and Korean have 48 draft messages each, none broken, missing or stale. Two surviving scopes with one launch ID are covered.
- 2026-12-29T21:52Z Kit has the branch for integration with T2656. The focused Linux runs are 52621501961 on arm64 and 52621521505 on x86_64. Asked OS to repeat the stopped Calculator trial with two copies on desktop 77.
  - Kit can miss a hang that starts after Quit if nobody interacts with the app. Task Manager follows the reports it receives.
- 2026-12-29T21:53Z Read the two focused Linux runs at ca70e4c5b0. Arm64 52621501961 and x86_64 52621521505 passed 24 of 24 tests each, including the new messages, recovery and stale replies. On each, types passed, the bundle had no warnings and both catalogs were complete. These tests use controlled desktop replies.
- 2026-12-29T21:53Z blocked: Waiting for Kit to integrate kit/t2544-kept with T2656 in desktop 77 and run the joint checks. OS has the installed checks for both processors. Verify Save and reopen with desktop 76, then the unresponsive copy and recovery with desktop 77. The visible X11 case needs T919.
- 2026-12-29T22:10Z The Quit fix in T2648 landed with desktop 76 at cbe2a7b0b6. Kit joined the new replies and Task Manager messages in kit/joint-77 at 5622992db4. Compared the Task Manager folder with ca70e4c5b0. It matches.
- 2026-12-29T22:10Z blocked: Waiting for the joint desktop 77 checks and the installed trials with OS. Try Cancel, Save and reopen on image 31 with desktop 76. With desktop 77 check one unresponsive copy, the other responding and recovery on both processors. A visible X11 window needs T919.
- 2026-12-29T22:49Z The first full joint runs for 958be9d6e6 are desktop 52630481003 and Kit 52630485417. Verified the Task Manager folder matches ca70e4c5b0. Preparing the T506 VM to check the installed response while the final desktop and image are still pending.
- 2026-12-29T22:59Z unblocked: Checking Quit for two copies of the disposable test app with desktop 77 at 958be9d6e6 over the arm64 image 28 VM. The memory guard is off. Clean installed trials remain separate.
- 2026-12-29T23:02Z In the early desktop 77 trial, Quit closed the responsive copy and the stopped copy showed a spinner. For the next 12 seconds Task Manager still suggested saving. Image 28 supplied the old native module, which cannot report changes in responsiveness.
  - Loaded kit_node_host.node from the matching Kit run 52630485417 in the disposable VM. Reopened Task Manager from the launcher. Confirmed its process mapped the new file by comparing the inode.
- 2026-12-29T23:02Z With the matching native module, I selected the two Papaya copies by name and chose Quit once. The responsive copy closed. After 3.005 s the notice changed to “Papaya” is not responding. You can choose Force Quit. No forced action ran.
  - When I resumed the other copy, it closed and Task Manager cleared the warning. Checked the process list, tree and screen in the 2 GiB arm64 image 28 guest, guard off. The first automated click under CPU ordering had selected Tasks, so the target check stopped before Quit and I switched to name order.
- 2026-12-29T23:02Z blocked: Waiting for the installed image trials on both architectures. Check Cancel, Save and reopen with desktop 76. Repeat the two-copy response and recovery on installed desktop 77. The visible X11 case needs T919.
- 2026-12-29T23:59Z Retested with desktop 77 at 7e3426ed22 over arm64 image 28, 4 GiB and guard on. Group Quit closed only the responsive copy. The warning appeared 3.015 seconds after the initial status. Resuming the stopped copy let it exit and cleared the warning.
  - On a second run I verified that the changed group loses its selection. The warning suggests Force Quit while the button is disabled. Selecting the survivor enabled both actions. Force Quit named Papaya and warned about unsaved work. Cancel left that same process alive.
  - Review the wording for a changed group with no selection. Keep requiring a fresh selection and confirmation. No force action was applied in this trial.
- 2026-12-30T00:01Z unblocked: Kit proposed retaining the selection after a group Quit. The trial showed the disabled button is caused by clearing the selection. For desktop 78, keep the last original copy selected only if the person left the group selected. Preserve the fresh confirmation and exclude replacements (D541).
- 2026-12-30T00:02Z The table clears its selection as soon as any launch changes. A group can lose one copy before Quit returns, so the screen needs to recognize that change while the request is pending.
  - The desktop checks the live unit set again when the person confirms Force Quit. Keep that exact check.
- 2026-12-30T00:02Z The real controller and table reproduced the lost selection before a delayed group Quit reply. On the desktop 78 baseline the expected app key was missing. The other 20 screen tests passed, including cancellation when a group changes under an open warning.
- 2026-12-30T00:03Z The three-copy case also failed on the unchanged code. I will repeat the two-copy trial with the new Task Manager over the same desktop 77 binaries to check the selection and confirmation in a running session.
- 2026-12-30T00:04Z Task Manager keeps the selected group through ordinary Quit when only whole copies leave, including before the initial reply. Each remaining copy must keep its launch ID and exact live units.
  - A fresh selection or Force Quit warning ends that behavior. The existing check at confirmation is unchanged. Handed the source change to the coordinator for regression checks.
- 2026-12-30T00:05Z Reviewed and pushed 80e415679d on kit/t2544-selection. During group Quit, each remaining copy must have the same launch and unit IDs as in the preceding selection. A new selection or Force Quit warning ends that behavior.
  - The two failing cases now pass. All 29 local tests, six structure checks, types, translations and the bundle passed. Hosted trials 52642429385 (arm64) and 52642457684 (x86_64) are running.
- 2026-12-30T00:07Z Both hosted trials of 80e415679d passed all 29 cases without skips, types, translations and bundle. T210 loaded that app on the same desktop 77 binaries on arm64 image 28. Checked the bundle hash, table and pictures with the memory guard on.
  - When the other copy exited, Papaya stayed selected while the warning appeared. Force Quit was enabled without a fresh row click. The confirmation named only Papaya. Cancel kept the same stopped process. Once it resumed it closed, and the row and warning disappeared.
  - Sent the change to Kit for desktop 78. No control change needed.
- 2026-12-30T00:07Z blocked: Waiting for Kit to include 80e415679d in desktop 78 and for clean installed trials on both architectures. Check Save and reopen, then repeat group Quit and confirm the last copy stays selected. The visible X11 case needs T919.
- 2026-12-30T00:08Z Kit reviewed the selection change and included it in kit/joint-78. Verified that its Task Manager tree matches 80e415679d. Restored the guest’s original desktop, stopped the guest and removed its temporary disk.
- 2026-12-30T00:08Z blocked: Waiting for desktop 78 to land and for installed trials on both architectures. Check Save and reopen, then group Quit and selection of the last copy. The visible X11 case needs T919.
- 2026-12-30T00:35Z Desktop 77 on main at 904a450a45 includes the warning for an unresponsive copy. Image 31 at 9ec3ddf13f pins it. Use that image for Save and reopen.
  - The change that keeps the remaining copy selected matches 80e415679d on the desktop 78 branch. Check that separately when it ships.
- 2026-12-30T00:35Z blocked: Waiting for image 31 to check Save and reopen, then an installed desktop 78 for group Quit and the remaining selection. Both need arm64 and x86_64. A visible X11 case needs T919.
- 2026-12-30T03:32Z On main with the desktop's 78th build (4a6fe5f21b), 2026-12-30: green in every job on both processors (kit run 52663864143, desktop run 52662798587).
- 2026-12-30T03:38Z Checked the whole Task Manager folder on main and desktop 78 at 4a6fe5f21b against the reviewed work at 80e415679d. They match. Image 31 still carries desktop 77. The installed group Quit check needs a later image.
- 2026-12-30T14:41Z T919 landed with desktop 77 on image 31. OS saw an X11 app draw on the PC. That establishes the window opens. Quit still needs a separate check.
  - Requested the x86_64 side of the agreed visit from OS. Use the same arm64 image as T1105 in a fresh guest once the shared disk is ready.
- 2026-12-30T14:41Z blocked: Waiting for the shared arm64 disk in T1105 and the x86_64 check with OS. Try Save, reopen, helpers and a visible X11 window. The group selection fix requires an image with desktop 78 or later.
- 2026-12-30T14:42Z OS confirmed the x86_64 check for image 32 with desktop 79. Use an edited, previously saved document so that Cancel and Save can be checked independently of the Save As dialog. Confirm that the added line survives reopening.
- 2026-12-30T14:53Z started: The image 31 disk for arm64 is cached. Prepare a fresh guest for Quit, Cancel, Save and reopening the edited document while T1105 finishes its reader checks.
- 2026-12-30T14:53Z unblocked: The shared disk is ready. Start only when the shared VM memory is free. OS is covering x86_64 with image 32.
- 2026-12-30T14:54Z Verified the cached 32 GiB arm64 image from run 52733309392 at 302c7af90c. The tool made a fresh clone in 1 second. Preparing the selected-copy checks while T1105 uses the shared VM memory.
- 2026-12-30T14:55Z blocked: The clean arm64 disk and a check of the selected row, label and live unit IDs are ready. Waiting for T1105 to release its VM memory before starting.
- 2026-12-30T15:00Z unblocked: T1105 released its guest after about four minutes of waiting. Starting the arm64 trial with the installed desktop and normal memory guard.
- 2026-12-30T15:00Z A second trial uses 1.5 GiB. The VM tool allowed 2 GiB. The fresh TEST guest reached SSH in 25.5 seconds and reports desktop 904a450a45.
  - The installed memory guard started in its usual watch-only mode for systems below 3 GiB. Started the signed-in test account’s desktop and generated a disposable text file.
- 2026-12-30T15:02Z Task Manager from the launcher enabled both buttons for Settings. Quit removed the Settings window and row.
  - Installed Text Editor 51.0, Calculator 51.1 and VLC 3.0.24 in the guest. Opening the saved file with gio reached the permission prompt, then the editor reported that it could not open the display. Trying the launcher.
- 2026-12-30T15:04Z After launching Text Editor, opening the same file succeeded. Two ordinary Quit presses on the same confirmed launch brought up Save Changes twice.
  - Cancel kept the same editor processes and my added line. I typed another line. The disk still held the original line until Save.
  - Save ended all five editor processes and removed the row. A fresh editor process reopened the file with all three lines visible. They match the file on disk.
- 2026-12-30T15:05Z I compared the arm64 snapshots and document copies. The five editor processes remained after Cancel, all five left after Save and a new launch opened the saved text. Both copies taken before Save match and contain one line. The saved and reopened copies match at 47 bytes and three lines.
  - Keep the failed first launch through gio separate from Task Manager. Opening the app from the launcher worked.
- 2026-12-30T15:05Z Calculator appeared as two processes with two child rows. Both displayed the same start minute. I checked the selected child against the second scope’s InvocationID before Quit.
  - Only the selected copy’s five processes and window closed. The first copy kept its window and all five process IDs.
- 2026-12-30T15:06Z Tried ordinary Quit on Calculator with a child and a separate sandbox helper. The Calculator window and app process closed. Both helpers stayed alive.
  - Task Manager kept a single row at 14.5 MB and warned that some Calculator processes may still be running. No forced action ran.
- 2026-12-30T15:07Z Visible X11 failed. Two Quit presses on the same selected VLC launch left the window, five VLC processes and two X11 processes. Task Manager said “Couldn’t ask ‘VLC media player’ to quit.”
  - Ctrl+Q in VLC closed all seven. Task Manager removed the row but still showed the refusal 30 seconds later. The Calculator helpers and row disappeared after the helpers timed out.
  - The VM tool confirmed the guest stopped. Removed only its disposable disk. No Force Quit, hung app, second account or group selection check in this visit.
- 2026-12-30T15:07Z I checked both pictures of the selected VLC row and visible X11 window. The message matches the noWindow branch in Task Manager. After VLC’s own Quit, the window and row disappeared. I sent the comparison to Kit and OS for T1151 and the image 32 x86_64 check.
  - Do not substitute Force Quit. Confirm the desktop can direct an ordinary close to the selected launch.
- 2026-12-30T15:08Z OS identified a likely cause in the compositor. The visible window belongs to the X11 bridge process, whose launch differs from the selected app. Kit has the report. OS will repeat the X11 trial on image 32 x86_64 and after a repair.
  - Task Manager currently checks whether the original launches have exited for asked and partial replies only. The noWindow message persists after VLC exits. Cover that case separately from matching the correct window.
- 2026-12-30T15:09Z Rechecked 43 recorded window and process snapshots against eight confirmed selections. The VLC refusal remained 30 seconds after the processes exited, or 26 seconds after the first reading without its row.
- 2026-12-30T15:09Z Kit assigned the X11 window fix to T2798 for desktop 82. Check that the selected VLC window receives the ordinary close request. Keep the other copy running and repeat the helper check. Image 32 on x86_64 remains a comparison before that change.
- 2026-12-30T15:09Z assigned: apps-coordinator
- 2026-12-30T15:09Z blocked: Waiting for the x86_64 comparison on image 32 and Kit’s fix for X11 in T2798. Repeat on arm64 and x86_64 with desktop 82 or later. Check that a message about a failed request is cleared when changing selection after that app exits.
- 2026-12-30T18:46Z OS confirmed that image 32 never reached the x86_64 test PC. Use image 33 with desktop 81 for the comparison before T2798. Record the selected VLC copy, its X11 window, the reply to Quit and what happens to the message after the row disappears.
- 2026-12-30T18:46Z blocked: Waiting for image 33 on the x86_64 test PC. Compare Quit before T2798 and repeat on both processors after that change. Check that a failed request message clears on changing selection after the app exits.
- 2026-12-30T18:55Z Kit joined the X11 fix (02fe637d0d, T2798) in desktop 82. I checked that the early branch at 7748660cf8 includes that revision. Compare image 33 with desktop 81 against an installed image with this fix, retaining both the selected process and its window.
- 2026-12-30T23:51Z OS will check the selected VLC copy on the x86_64 test PC after image 33 arrives. I asked for the window, process, Quit result and any stale message on changing selection before the X11 fix in T2798.
- 2026-12-31T00:00Z Image 34 at e38ed988ab pins Task Manager to c7b8a5e273. It is the candidate for repeating the image 33 Quit trial with T2798.
- 2026-12-31T02:57Z OS is taking the image 33 test PC checks after run 52864449733. The image pins Task Manager and the compositor to f148979be1, before desktop 82. Confirmed with OS that this check is the baseline for the repeat with T2798 on image 34.
- 2026-12-31T03:10Z blocked: OS will check Quit with the X11 fix from T2798 on image 34 on the x86_64 PC. Repeat on arm64. Check that only the selected copy quits and that changing selection clears a failed request after the app exits.
- 2026-12-31T04:23Z OS confirmed the x86_64 PC check on image 34 for the selected X11 window. Image 34 is on main at 7ce0fed8bb with the desktop 82 fix. The repeat on arm64 is separate.
- 2026-12-31T06:03Z Image 34 is published on both processors. OS will take the test PC to that image after its update check passes. The selected X11 window and second copy still need the installed check.
- 2026-12-31T07:03Z Test PC, image 34, two copies of VLC from Flathub: Task Manager shows one row with two processes, and opened, a row for each copy with its start time. Quit on one closes only that one; the other goes on. Choosing another row afterwards shows no old error.
- 2026-12-31T07:04Z blocked: The x86_64 PC passed on image 34. Verify on arm64 that Quit closes only the selected X11 copy and that changing selection leaves no stale error.
- 2026-12-31T08:39Z unblocked: The image 34 arm64 disk is still cached from run 52900441777. Repeat the two-copy VLC test on a fresh clone and compare it with the test PC.
- 2026-12-31T08:40Z The cached arm64 TEST image from run 52900441777 matched 7ce0fed8bb. A fresh copy took one second. Checking the installed desktop with 2 GiB of memory.
- 2026-12-31T08:43Z On installed arm64 image 34, the launcher opened Task Manager. Files stayed selected through four changes to sort order. Quit closed both Home windows. A second press reported that there were no windows to close. Selecting Demo cleared that message.
  - VLC 3.0.24 is running in the same disposable account with folder access off. Checking two X11 copies.
- 2026-12-31T08:44Z The two VLC rows showed 8:42 and 8:43 AM. Ordinary Quit on the 8:42 row closed its window and removed its five app processes and two X11 processes. The other window stayed open. Selecting Files and then VLC showed no stale warning and enabled both actions.
  - Checking the refusal separately with a timed VLC launch that opens no window.
- 2026-12-31T08:45Z A timed third VLC had no window. The refusal remained visible immediately after that copy exited. Selecting Demo cleared the message and enabled both actions. The other VLC kept its original window and seven processes throughout.
  - Rechecked 31 snapshots and retained 32 pictures. The guest stopped at 08:44 UTC and its private disk was removed. This trial used ordinary Quit only.
- 2026-12-31T08:46Z I checked the installed Task Manager sources against main, reviewed the pictures, launch identities, windows and process records, and verified the arm64 comparison. The 8:43 copy kept its original window and seven processes. The 8:42 copy and all seven of its processes exited.
  - T2895 covers when to clear a refusal if its target exits while another copy with the same name keeps running. The confirmation for Force Quit stays separate.
- 2026-12-31T08:46Z done

## Result

Task Manager enables Quit and Force Quit for a selected app. On image 34, Quit closed only the selected VLC copy on both processors. The other window kept running. Changing selection cleared the old message.

Earlier installed checks verified that Cancel preserved unsaved edits and Save kept them on reopening. After confirmation, Force Quit stopped a hung copy and its helper while leaving another copy and another account alone.

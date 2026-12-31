---
id: T2559
title: Settings — Let each app ask the computer to confirm your identity
status: done
owner: apps-coordinator
area: apps
created: 2026-12-29
updated: 2026-12-30T14:28Z
parent: T2530
---

## Goal

In Settings let a person see and change whether an installed app can ask the computer to confirm their identity (D475). Keep the system prompt separate. The app gets only the result.

Use the current Settings layout while T372 is in review. Kit supplies the permission dialog and shared answer service in T2558.

## Done when

- [x] Show only eligible installed apps. Distinguish an unanswered request from a refusal and from an unavailable service.
- [x] Save through Kit with the current revision and show only confirmed results. Check app replacement, refusal and an uncertain reply.
- [x] Verify both Linux architectures and the installed first-launch and change flow with OS and Kit.

## Log

- 2026-12-29T07:41Z started: Following the existing Settings layout for a per-app permission. Checking the installed app list, first-launch state and revision handling with Kit and OS.
- 2026-12-29T07:44Z Kit T2558 published b5daa610d8 for the dialog and answer service. Prepared the Apps branch from the desktop 70 tree plus that change. The Settings baseline passed the type check.
  - The app will use its current sidebar and section controls. One check exercises the controller with saved choices and changes to installations. A separate Linux check will exercise the switch.
- 2026-12-29T07:44Z The Linux test will open App Permissions from the existing isolated Settings fixture. It will hold a generated switch reply while checking the last saved value and the disabled controls. No installed apps or live permissions are involved.
- 2026-12-29T07:45Z The new window restoration check failed on the existing page list. After reopening, the saved App Permissions page fell back to Battery. App Permissions will restore in the same window without adding a new external link.
- 2026-12-29T07:46Z Settings controller work started. Kit supplies answer revisions and a separate installed-app access reading. I will check both before enabling a change and retire callbacks across refreshes.
- 2026-12-29T07:48Z The headless Settings check now opens App Permissions with five generated rows. It captures the page at the default and minimum sizes, uses Tab and Space, then checks both switches and the unanswered choice before and after the reply. Python syntax and whitespace checks passed.
- 2026-12-29T07:49Z App Permissions now restores with its Settings window. All 16 window checks passed after adding the page to the saved list.
  - A confirmed yes or no gets a switch. A missing answer after first launch shows Not Set. Apps still waiting for first launch say Ask on Next Open. Unavailable readings and unconfirmed saves offer Check Again.
- 2026-12-29T07:49Z The controller type-checks. Apps without any saved choices are absent from the full list. A separate read for such an app must confirm the permission word at the same revision before it offers a choice.
- 2026-12-29T07:49Z The Settings type check passed with the new test and controller. The isolated fixture bundled with no warnings. The Apps coordinator will run the headless checks and inspect the captures on Linux.
- 2026-12-29T07:50Z Nine controller checks passed with generated readings. They cover first launch, explicit no, unavailable data, reinstall before a press, a late save after removal, another window, a changed revision, refusal and an uncertain reply. Closing the page retired callbacks during a bounded scan.
- 2026-12-29T07:51Z All 11 controller checks and the Settings type check passed. The last two checks cover an unsupported write and an unreadable declaration that would otherwise look like an empty list. The controller and tests are ready for review. Linux and installed-service verification remain open.
- 2026-12-29T07:53Z Reviewed and signed ca9cc76288 on kit/t2559-permissions after the Kit T2558 change. All 104 Settings tests and six structure checks passed, along with types, catalog checks and the app bundle.
  - The combined Settings and Files trials started on arm64 (52476494841) and x86_64 (52476507233). No matching Kit binaries were available. The previous x86_64 trial took about 13 minutes including compilation.
- 2026-12-29T07:57Z Kit confirmed the dialog in desktop 70 at 5b76d27a3b. The Settings code uses the same answer service and checks the first-start flag. Matching the final label and checking an app with both notification and identity answers before desktop 71.
- 2026-12-29T07:58Z Matched the dialog’s final wording in the page, search and Linux check. Ran the Settings controller against Kit’s stand-in answers socket with two permissions for the same app. Allowing identity checks advanced the revision once and left notifications off.
  - All 105 Settings checks, types, the production bundle, catalogs and six structure checks passed locally. The first Linux trials are on the earlier punctuation. The installed service still needs its own check.
- 2026-12-29T07:58Z checked: Save through Kit with the current revision and show only confirmed results. Check app replacement, refusal and an uncertain reply.
- 2026-12-29T08:03Z On arm64, the page and all five states fit at 980 × 680 and 720 × 480. Tab reached Calendar. All three controls stayed disabled and Calendar stayed off until the reply. Its switch then turned on.
  - The saving check failed because it looked up the outer row. I read the accessibility tree. SectionRow exposes its status on the label. The corrected check requires the full Saving… announcement and saves the picture.
- 2026-12-29T08:03Z checked: Show only eligible installed apps. Distinguish an unanswered request from a refusal and from an unavailable service.
- 2026-12-29T08:04Z The Settings reruns at 0ef87a333e include the final label and the two-permission check. The hosted jobs are 52478128500 on arm64 and 52478147305 on x86_64. They compile the native module again because no matching Kit build is available.
- 2026-12-29T08:06Z The x86_64 trial had the same saving assertion as arm64 and no other failures. Both sets of screenshots and accessibility trees matched byte for byte at the two sizes. Waiting for the corrected Settings runs.
- 2026-12-29T08:08Z Arm64 rerun 52478128500 passed all 109 Settings behavior checks, 105 unit tests and six link checks. I read the minimum-size pictures and the accessibility tree. While saving, Calendar stayed focused, disabled and unchecked. The label was a polite status. The confirmed reply turned Calendar on.
- 2026-12-29T08:14Z The x86_64 rerun 52478147305 passed the same 105 unit, six link and 109 behavior checks with no skips. The pictures and accessibility trees at both sizes and during the save match arm64 byte for byte.
  - The commands took 156 seconds on arm64 and 481 on x86_64. Only arm64 had a renderer build to reuse. Sent the four Settings commits through 0ef87a333e to Kit for desktop 71. OS has the first-launch, update and reopen steps.
- 2026-12-29T08:14Z blocked: Waiting for the full desktop 71 checks and a clean installed image with both the dialog and Settings. Confirm the saved choice across launches and updates on the real service with T2530 and T2558.
- 2026-12-29T08:16Z Kit included Settings in desktop 70 at a19c4d6dc9. I compared all of apps/settings with 0ef87a333e. They match, and the dialog and Settings use the same label. Software is in the same candidate.
  - Kit reports that the combined type, structure and shard checks passed. A sign-in stall still needs a repair before the full runs. Image 26 can enable the question once it includes the landed desktop 70 revision.
- 2026-12-29T08:16Z blocked: Waiting for desktop 70 to pass its full checks and land. On a clean image 26 with that revision, verify first launch, a change in Settings, reopening and an update with OS and Kit (T2530, T2558).
- 2026-12-29T09:55Z Desktop 70 landed at 321a7949e8 with 6368c8c8af. Compared the Settings source with the reviewed bd4afefdff candidate. It matches.
- 2026-12-29T09:55Z blocked: Waiting for image 26 with T2530 and T2558. Verify the first question, changing its answer, reopening and updating an app.
- 2026-12-29T14:19Z blocked: Check that image 27 enables the question from T2530 and T2558. With OS and Kit, verify the first question, changing the answer in Settings, reopening and updating an app.
- 2026-12-29T18:15Z Images 27 and 28 landed together at 5388602ded. Both the standard and test Flatpak configurations request reauthentication for eligible packages. The first-launch dialog and Settings at the pinned desktop revision 5d1470103d both say “Ask you to confirm it’s you”.
  - This checks the shipped configuration. The answer still needs to be exercised on the installed system.
- 2026-12-29T18:15Z blocked: Waiting for image 28 on the test PC. Verify the first question, change the answer in Settings, reopen the app and check the choice after an update with OS and Kit.
- 2026-12-29T18:30Z OS clarified the scope of T2530 and D475. Images 27 and 28 include the permission switch and its saved choice. The desktop password prompt is still missing, so an app cannot yet receive an identity check result.
  - The installed Settings trial can proceed independently. Verify that changing the permission preserves the choice across launch and update. A saved yes does not establish anyone’s identity.
- 2026-12-29T18:30Z blocked: Waiting for image 28 on the test PC to check the first-launch permission, changing it in Settings, reopening and updating the app. T2530 tracks the separate password prompt.
- 2026-12-29T23:24Z blocked: Waiting for OS to confirm image 29 on the test PC. Check the first permission question, changing its answer in Settings, reopening the app and updating it. The password prompt remains separate in T2530.
- 2026-12-30T00:36Z OS confirmed that image 29 or 30 can be used on the test PC. Compared the complete Settings source at both pinned revisions. They match. The delayed arm64 build is independent of this hardware check.
- 2026-12-30T00:36Z blocked: Waiting for OS to confirm image 29 or 30 on the test PC. Check the first permission question, change its answer in Settings, reopen the app and update it. T2530 covers the password prompt.
- 2026-12-30T01:00Z unblocked: Check the first permission question and saved choice in the same image 30 arm64 guest as T498. The physical test PC remains separate.
- 2026-12-30T01:04Z The disposable Papaya app requests only Wayland and the permission to ask for an identity check. Use the same app ID and the same declared permission for the update. Compare the switch to the saved answer before and after each launch. The password prompt is outside this check.
- 2026-12-30T01:13Z blocked: Waiting for the arm64 image 30 disk in T498 for the first launch and Settings trial. The test PC is separate.
- 2026-12-30T01:27Z unblocked: Testing the first launch and saved answer on the installed arm64 image 30 in the T498 guest.
- 2026-12-30T01:29Z On a fresh arm64 image 30 TEST guest (run 52635974972), launched Papaya from the launcher. Open New App showed one switch, Ask you to confirm it’s you, on, and the sample reason. Open launched its window. The answer service reported yes at revision 1.
  - Launched Settings from the launcher. App Permissions showed Papaya checked and explained when changes take effect. Switching it off gave an unchecked control and the service reported no at revision 2.
- 2026-12-30T01:30Z Closed both windows, relaunched the same build (58ea7f99c6fb), then updated to a different build (072186e73f8e) requesting the same permission. Both launched from the launcher without asking again.
  - The service still said no after reopening at revision 2 and after the update at revision 3. A fresh launch of Settings showed the switch off. This checks permission to request confirmation, separate from the password prompt in T2530.
- 2026-12-30T01:36Z Reinstalled the same build while the check before saving was interrupted. Settings showed Ask on Next Open. The launcher asked again. Declined the permission and opened the app. The service recorded no at revision 7 and the switch returned unchecked.
- 2026-12-30T01:36Z blocked: Waiting for the test PC to check first launch, changing the switch, reopening and updating on x86_64. The arm64 trial passed. T2530 covers the separate password prompt.
- 2026-12-30T01:42Z OS has both x86_64 artifacts. The test PC must first complete its signed update from image 24 to 29 after main run 52635222414 passes. OS plans a combined desktop visit after the ordinary update to image 30.
- 2026-12-30T07:57Z OS will check saved identity and microphone choices first on the image 31 visit, then Files. Image 30 reached the PC. The x86_64 Settings trial is pending.
- 2026-12-30T14:26Z Seen on the test PC with image 31 (desktop 77): this part of the visit list passes. What is left open went to the apps coordinator.
- 2026-12-30T14:28Z unblocked: OS completed the x86_64 check on image 31 with desktop 77. I checked the first-launch, Settings and recovery pictures against the arm64 trial and confirmed that 6368c8c8af is on main.
- 2026-12-30T14:28Z The first launch showed the reason with the switch on. The test app opened after approval. Turning the switch off in Settings persisted through reopening and updating to another build. After the apps service restarted, Settings showed the same off state and microphone on without another write.
- 2026-12-30T14:28Z checked: Verify both Linux architectures and the installed first-launch and change flow with OS and Kit.
- 2026-12-30T14:28Z done

## Result

A person can see and change which installed apps may ask the computer to confirm their identity. The permission follows the installation through an update. Reinstalling the same build asks again.

Verified the permission flow on arm64 image 30 and the x86_64 test PC on image 31. The password prompt itself belongs to T2530.

---
id: T2446
title: Settings — Change your own password
status: done
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-29T07:36Z
parent: T498
---

## Goal

Use the system password fields in T1825 for the current password and the new one entered twice. Show a clear result, including when the service cannot confirm the change. Keep the Power and Sound pages working.

Kit handed the Settings page to Apps on 2026-12-28. Use the current layout while T372 stays open, as the lead coordinator directed.

Only change your own password. Adding people, replacing a recovery key and switching on advanced protection wait for T1984.

## Done when

- [x] The signed-in person can change their password from Settings when their account allows it. Return and the button apply the same checks.
- [x] Kit keeps the three inputs private. Tests with synthetic text check the app state, saved data and logs and show the checks would catch ordinary text.
- [x] Review the running page, both Linux architectures and an installed trial with a disposable account. Land through the shared Kit build.

## Log

- 2026-12-28T18:13Z started
- 2026-12-28T18:14Z Working from Kit 64 on main, 695216e4b. The page, controller tests and Linux checks share kit/t2446-settings. The page only asks the accounts service to change the signed-in person’s password.
- 2026-12-28T18:14Z Settings Node checks will drive Kit’s password handles with a fake host and hold service answers to exercise double submission and account changes. The Linux trial covers actual typing.
- 2026-12-28T18:14Z Use the current field guidance from T1900. A person can press Change Password or Return with a missing or mismatched entry. Focus the first field that needs correction and show the reason there. Do not send an invalid change.
- 2026-12-28T18:15Z Kit reads the account list directly from a file. I am setting up the Linux check with a disposable list and Kit’s test socket, isolated from the system service.
- 2026-12-28T18:15Z The Password page will use Kit’s account list, permission for the signed-in account and three private fields. Return and Change Password will focus the first field that needs attention, following T1900.
- 2026-12-28T18:15Z The Apps plan and task landed at a11370fbe. The original Settings types passed on the Kit 64 base before the page change.
- 2026-12-28T18:16Z Kit asked for the final branch based on main after Kit 65 lands. The current branch is for trials. Kit 66 takes reviewed changes until 03:00 UTC on December 29.
  - OS agreed to an isolated test image and disposable account. Send the control names for G7 once the branch is available. Check sign-out and reopening the folder with the new password, refusing the old one, and leaving the account unchanged after invalid input.
- 2026-12-28T18:17Z The new restore check passed for Sound and failed for Password on the unchanged controller, which reopened Battery. It closes the database between visits and checks every saved window column.
- 2026-12-28T18:18Z All eight existing Settings checks pass with the new Password restore case, including Power, Sound and the existing links. The separate form checks are drafted.
- 2026-12-28T18:19Z Added Password to the Settings sidebar, search and window restoration. The page asks only for the current account’s password change and warns when an administrator knows the password.
  - The Settings type check and all six Kit structure checks passed. The running page and service behavior still need verification.
- 2026-12-28T18:20Z Seven form checks pass with the fake Kit host. They cover Return and a click, mismatches in the same turn, expiry, account changes, a late reply, and a required wait measured with a simulated clock. The Kit stand-in refused the first request and accepted a fresh one.
- 2026-12-28T18:21Z The test-only Settings entry builds and type-checks. It uses the real page, three native fields and Kit’s test socket with a disposable account. The shipped bundle is checked separately with no accounts service.
- 2026-12-28T18:21Z The full Settings suite passed 77 checks. An added assertion then reproduced a stale form error after typing a correction, for both missing and incorrect entries. The page agent is updating the controller.
- 2026-12-28T18:22Z Reviewed five offscreen Settings cases with the Kit 64 module, including the smaller window, administrator warning, absent service and missing permission.
  - The 720 by 480 page shows three separately labelled textboxes, Clear and Change Password. They fit in the view in both themes. The test uses a disposable list. An installed check remains.
- 2026-12-28T18:22Z All 77 Settings Node checks pass after the field correction. The new cases confirm that editing removes the refusal and the result follows the account revision. The Kit stand-in received the revision and two pairs of flags, with no text or third field.
- 2026-12-28T18:23Z The Linux check covers unavailable and denied accounts, both submit paths, mismatch, incorrect current password, success and an unanswered request. The same made-up word must be visible in ordinary search.
  - Local checks passed for 21 synthetic marker cases, two socket-pair requests, account replacement and shell syntax. The headless Linux run is with the Apps coordinator.
- 2026-12-28T18:23Z Fixed stale errors after a field is corrected and bounded each wait against the clock moving backward. The Settings type check and Kit structure checks passed again. The six Settings source files are ready for integration review.
- 2026-12-28T18:23Z Trial a98120246 on kit/t2446-settings is running on arm64 (52357354082) and x86_64 (52357374154). Both use the native build from Kit 64 run 52345559535.
  - Confirmed the tests catch four deliberate mistakes in disposable copies. Each failed where expected when repeat checking, duplicate prevention, late reply handling or clearing the repeat field was left out. All seven form checks passed in the unchanged copy.
- 2026-12-28T18:26Z Reviewed the refusal, repeat mismatch, success and lost reply offscreen. The repeated field and current field each show focus and invalid on the appropriate refusal. Kit omits descriptions of private fields from Inspect and shows a bubble to the user. Confirmed the IDs and states with OS for G7.
- 2026-12-28T18:28Z Five minutes into both hosted trials. Both jobs started with the matching native module and were running at the last status check. The runner returns the test output when the job finishes.
- 2026-12-28T18:30Z Reviewed a98120246. Both hosted trials passed, arm64 52357354082 and x86_64 52357374154. Each passed type checking, 77 Node tests and 143 behavior checks across settings, password, password-call and drawn-on. No skips or unjudged results.
  - The 51 Settings checks include both submit paths, wrong current, permission changes, a lost reply without a retry, and success against a disposable service. The four pictures and trees matched byte for byte across architectures. Reviewed Password, Power, unavailable and Sound.
  - The synthetic text appeared in ordinary search. No marker appeared in the form’s inspection data, controller records, logs or saved database. Kit’s field and call checks found ordinary text in JavaScript memory and neither password. The field check found no copy after closing.
  - The installed change and sign-in trial with the real service still need the disposable OS image. No existing account was used.
- 2026-12-28T18:30Z checked: Kit keeps the three inputs private. Tests with synthetic text check the app state, saved data and logs and show the checks would catch ordinary text.
- 2026-12-28T18:30Z blocked: Waiting for Kit 65 on main, expected around 22:30 UTC. Apply the trial to that version and run both architectures before the 03:00 UTC cutoff for Kit 66. OS is preparing the installed account test for the image that includes it.
- 2026-12-28T18:30Z unblocked
- 2026-12-28T18:30Z Kit asked for one additional check. After a wrong current password the new pair remains in the native fields. Close that page without another submission and verify disposal in Settings itself. Use only the disposable account fixture and Kit’s existing check.
- 2026-12-28T18:31Z The added refusal will leave the new pair in place until a switch to Sound. The check will use Kit’s existing assertion with the disposable Settings process, then reopen Password and verify all three fields are empty.
- 2026-12-28T18:33Z Added the unfinished-change check in Settings. It verifies the three handles before and after switching to Sound, reopens an empty form, and checks for no resubmission.
  - Python syntax and six simulated result cases passed, including deliberate stale handles, retained text, and a missing ordinary-field control. The hosted run checks the actual application.
- 2026-12-28T18:33Z Trial 599d76cba adds only the Settings check requested by Kit. Started 52359132247 on arm64 and 52359139394 on x86_64 with the same Kit 64 module. The application code is unchanged from a98120246.
- 2026-12-28T18:36Z Both trials of 599d76cba passed all 69 Settings checks. After refusal only the new pair remained in the native fields. Switching to Sound removed it, and reopening showed three empty fields with no new request.
  - On both visits the check found ordinary search text in JavaScript and no password text there. It found no retained message, no input markers in logs, serialized controller or database, and no marker in the disposable Settings process after leaving the page. All four screenshots and trees matched the earlier runs.
  - The Settings part grew from 14 to 23 seconds on arm64 and from 13 to 53 seconds on x86_64 in these two samples. Watch the combined build for a slower runner.
- 2026-12-28T18:36Z blocked: Waiting for Kit 65 to land on main. Prepare a fresh branch from that landing for Kit 66 by 03:00 UTC on December 29 and rerun both architectures. OS will check changing the password and signing back in on a disposable VM.
- 2026-12-28T19:56Z unblocked
- 2026-12-28T19:56Z started
- 2026-12-28T19:56Z Kit 65 landed at 3d698d72c. Its apps, desktop and Kit sources match the combined branch at 1c167502b. Preparing the page and its checks together from this landing for Kit 66.
- 2026-12-28T19:58Z Signed and pushed d010e7873 on kit/t2446-66, one commit on 3d698d72c. All fourteen files match the reviewed trial 599d76cba. The main build 52373541008 is preparing both sets of Linux binaries.
- 2026-12-28T20:03Z Started the arm64 rerun 52373975631 on d010e7873. The main x86_64 compositor took 3 minutes 51 seconds. Waiting on the matching x86_64 application binaries before starting that rerun.
- 2026-12-28T20:05Z Run 52373975631 passed on arm64 with the Kit 65 binaries from 52369184364. Type checking, all 77 Settings tests and 161 checks across Settings, password, password-call and drawn-on passed. All four pictures and their trees match the earlier trial byte for byte.
  - On the password page the scan saw only the expected new field after the current password was refused. After leaving it saw none. Both visits found ordinary search text and no password in JavaScript. The controller, database and logs had positive controls and no typed marker.
- 2026-12-28T20:08Z Kit 65 built the x86_64 binaries in 11 minutes 49 seconds. Hosted run 52375685179 started on d010e7873 using those binaries.
- 2026-12-28T20:16Z Kit reviewed the change and accepted it for build 66 subject to the x86_64 result. The hosted job is still in progress eight minutes after dispatch. The previous full x86_64 trial took 47 seconds to prepare and 284 seconds to run.
- 2026-12-28T20:16Z The x86_64 run 52375685179 passed types, all 77 Settings tests and the same 161 behavior checks as arm64. All four pictures and their trees were identical across architectures. The command took 351 seconds on x86_64 and 264 on arm64.
  - On both machines the ordinary text control was detected. After a wrong current password only the new value was still in Kit. Leaving removed it. All fields reopened empty without a second request. No input marker appeared in JavaScript, the controller, database or app log.
  - Sent the results and the four earlier deliberate failures on identical page sources to Kit and OS. T2447 will exercise a disposable account after installation.
- 2026-12-28T20:16Z blocked: Waiting for the combined Kit 66 checks and merge, then the T2447 sign-out and sign-in test with a disposable account on the installed image.
- 2026-12-28T20:17Z Kit included the page in kit/joint-66 at f2d0d64073 and reports that types, wording checks and 77 of 77 Settings tests passed together. Compared all 14 files with d010e78734 and all ten T775 files with 4d5e489390. They match exactly. The full combined run and installed disposable account trial remain.
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.
- 2026-12-28T22:52Z Compared the entire Settings tree at a936014a4d on main with the reviewed d010e78734. They are identical. The installed sign-out and sign-in trial in T2447 needs an image with Kit 66 or later.
- 2026-12-28T22:52Z blocked: Waiting for OS T2447 on a test image with Kit 66. Check the running Settings page and sign out and back in with the disposable account.
- 2026-12-28T22:57Z OS confirmed the disposable account check in T2447 for image 23, the first with desktop 66. The installed sign-in result is still outstanding.
  - Combined Kit run 52393886715 passed unit tests but failed the screen-reader sequence on both architectures. Desktop run 52393956948 passed all eight parts on each. Verified the T2431 test fix on main and read trials 52396877366 and 52396886453. Both repeated the affected sequence twice with 164 passes and no failures or unjudged results each time.
- 2026-12-29T05:24Z Image 23 reached main at 145881156f with desktop 67 and the T2447 test. OS still has the installed sign-in and wrong-password checks open.
- 2026-12-29T05:24Z blocked: Waiting for OS T2447 to verify the installed Settings page, sign-out and sign-in with a disposable account on image 23.
- 2026-12-29T07:24Z unblocked: OS completed the disposable account trial on the test PC with image 23.
- 2026-12-29T07:24Z OS verified Settings on installed image 23 (1.20261229.8824) under a disposable account without administrator rights. A mismatched repeat and a wrong current password each gave the error at the right field. The remaining fields kept their values.
  - Settings confirmed the change. After sign-out the old password was refused and the new one opened the account and its folder. OS removed the test account. T2447 still tracks automating this check.
- 2026-12-29T07:24Z checked: The signed-in person can change their password from Settings when their account allows it. Return and the button apply the same checks.
- 2026-12-29T07:25Z Rechecked the saved results from 52373975631 and 52375685179. Each has 77 passing unit tests and 161 passing behavior checks, including Return and the button. I reviewed the cleared form and success message. The page and controller on main match d010e7873.
- 2026-12-29T07:25Z checked: Review the running page, both Linux architectures and an installed trial with a disposable account. Land through the shared Kit build.
- 2026-12-29T07:25Z done
- 2026-12-29T07:36Z I reviewed the installed image 23 pictures. On a mismatch, the repeat field cleared and took focus. On a wrong current password, that field cleared and took focus. The other two fields stayed masked in each case. Success cleared all three. Kit closed T1825.

## Result

Settings lets a person change their own password. The installed check on image 23 confirmed both field errors and a successful sign-in with the new password after the old one was refused.
The page reached main in desktop 66. OS tracks the automated image test separately in T2447.

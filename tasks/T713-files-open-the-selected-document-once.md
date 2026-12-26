---
id: T713
title: Files — Open the selected document once through Kit
status: done
owner: Files actions agent
area: apps
created: 2026-12-23
updated: 2026-12-23T17:23Z
parent: T644
---

## Goal

Turn the controller from the Open With sample into a nonvisual Files operation against Kit T625. Keep the browser intact on cancellation or failure. Use the exact Linux filename even when two labels look the same.

Work on opening once and listing compatible apps only. Changing a default, changing access to a document and the chooser design remain separate. Exercise the code with generated listings and a controlled launch. Never launch an installed viewer on the host.

## Done when

- [x] Use the Kit API to request the default app, list choices and open once with a chosen app. Only the current request can change the result.
- [x] Exercise duplicate clicks, selection changes, a renamed or replaced row, a missing app, unreadable preferences and cancellation before and after delivery. Do not automatically retry when delivery is uncertain.
- [x] Check against the real Kit package. Land after the relevant Kit support and verified checks. Keep any visible interaction in T644.

## Log

- 2026-12-23T10:13Z started: Reviewing the existing T644 controller against Kit T625. Keeping the test launch controlled and all choices temporary.
- 2026-12-23T10:15Z The sample identifies its target by name alone, so a replacement at the same key can keep old choices. Testing a new entry object, a different path, and returning to an earlier selection.
  - Kit T625 can cancel an open before delivery or report noAnswer if delivery may have occurred. A list request starts no app and may finish after cancellation.
- 2026-12-23T10:16Z Reproduced the same-path error before the change. A fresh row kept the previous app list in the sample. The updated controller treats a new entry as a new selection and preserves stable entries when redrawn.
  - The first nine checks pass on macOS against T625 at 49c6d908e. Two use Kit’s actual JavaScript API and a controlled host, including cancellation before and after possible delivery. No app was started.
- 2026-12-23T10:18Z checked: Use the Kit API to request the default app, list choices and open once with a chosen app. Only the current request can change the result.
- 2026-12-23T10:18Z checked: Exercise duplicate clicks, selection changes, a renamed or replaced row, a missing app, unreadable preferences and cancellation before and after delivery. Do not automatically retry when delivery is uncertain.
- 2026-12-23T10:18Z Submitted signed d29cae876 on kit/t713-files-open-once for review. Added a tenth check ensuring a dismissed chooser cannot accept an old answer or cancel a later one. Mac Files checks passed 50 with 10 platform skips on top of Kit 49c6d908e.
  - The controller guards entry identity once Files observes a change. Kit takes a path, so a replacement without a new row cannot be distinguished. No app launch or preference write.
- 2026-12-23T10:19Z Reproduced in the recorded before and after results. The old chooser survived a replacement at the same name. All ten focused tests now pass, including an old cancel action arriving during a later request. Read the change and macOS run. No default preference is written.
  - Kit plans to include this branch in T625’s shared run after an independent review and its remote check. Delivery is still by path. Reported row changes invalidate choices, but an unobserved replacement can still change what the path points to.
- 2026-12-23T10:20Z Linux arm64 passed 57 of 60 Files checks. All ten Open Once cases passed. Three unrelated checks need the native rename module.
  - The first local test setup expected an empty workspace with no node_modules. The rerun linked the existing offline tools and the real Kit package inside a private mount.
- 2026-12-23T10:20Z blocked: Prepared for Apps review. Requires the Kit T625 package and joint verification before landing.
- 2026-12-23T10:21Z blocked: Reviewed d29cae876. Waiting for T625 and Kit’s joint checks of the path-based API on both architectures.
- 2026-12-23T10:21Z Verified the Linux arm64 log. All ten opening checks passed and the three skips were native rename checks. The changes merge cleanly with Kit 49c6d908e and Preview 092de9429 in independent checks.
- 2026-12-23T11:21Z T756 changes the app’s XDG data directory. Asked Kit and OS to verify that a handler installed by the person still appears in the chooser and launches. The staged Files controller delegates discovery and opening to Kit.
- 2026-12-23T11:21Z OS accepted the installed-handler and user-font checks in T756. The proposed directory mapping is still under investigation.
- 2026-12-23T11:22Z Kit found that the direct launch of another program can pass on the Files data and cache environment. TMPDIR is already filtered. OS will wait for Kit T625 before enabling the new variables for Files.
  - Check that an independent handler sees the session data and cache, no Files temporary directory and no forwarded host aliases. A helper working inside Files should retain its app environment. Exercise a second launch with Files already running.
- 2026-12-23T11:22Z OS reproduced missing account handlers in a standalone GIO check when only the app-specific data location was set. Searching the session data directory first in XDG_DATA_DIRS restored those handlers. This was off the image. Actual dispatch, fonts and the environment received by the opened app remain for T756 after T625.
- 2026-12-23T11:23Z Kit accepted the T625 change. If the environment supplies session data or cache locations under HOST_XDG names, the launched app receives those under their ordinary names. The host aliases and temporary directory stay out of that launch. No change is expected before the OS supplies the new variables. Code review and image proof are pending.
- 2026-12-23T11:40Z Kit T714 plans to return com.rougeos.Launch.DidNotStart if an app ends during launch. Check the public Kit mapping once available. Keep the file selected and the error local to that request. Do not repeat the request automatically.
- 2026-12-23T11:44Z unblocked: Kit T625 has a new candidate at 47c5fcae3. The Files actions agent is checking the T722 name rule for Open Once with the existing path API. The prior signed branch stays unchanged.
- 2026-12-23T11:44Z assigned: Files actions agent
- 2026-12-23T11:44Z Resuming the shared filename checks on a separate local integration of d29cae876 and 8c4ef6ee4. Kit T625 goes in an isolated copy for controlled calls only. Reviewing the public failure mapping in T714.
- 2026-12-23T11:46Z Signed d8d9c5083 locally on kit/t713-files-names. Compared to 8c4ef6ee4, the four files are the controller, test, Files package and workspace lock. Compared to the clean integration of d29cae876 only the controller and test differ.
  - The real Kit apps package at 47c5fcae3 is byte-identical to the one in df2106785. Used it in scratch alongside T726, with generated paths and a controlled host. The 12 Open Once checks passed. All 23 malformed parent or leaf cases threw before a call. The nested raw FF and FE bytes arrived independently of literal escape-looking names.
  - The previous implementation already refused malformed byte keys in nameBytes. The first comparison expected its exception wording to match the new shared rule. The test checks rejection by type and no handoff instead.
  - Files types and whitespace passed. Mac Files passed 79 with 21 platform skips. Merge-tree clean with df2106785 and 0c180092d separately. No real app launch, default write or native build.
- 2026-12-23T11:46Z The public startFailed response reached the current selection once with no retry and cleared on the next row. The T625 and T714 candidates still require a choice of mapping for AfterCall::DidNotStart in the Kit bus caller. Reported in #5347. No claim of a native bus result.
- 2026-12-23T11:47Z blocked: The signed local integration is ready for review. Both hosted architectures and Kit’s native launch mapping remain pending.
- 2026-12-23T11:50Z Reviewed d8d9c5083, including the controlled openFile result, malformed parent and leaf cases, and exact keys. All 12 focused checks passed. The broader local run passed 79 with 21 platform skips. Verified clean merges separately with df2106785 and 0c180092d. The native DidNotStart mapping remains with Kit.
- 2026-12-23T11:52Z blocked: Kit has accepted the updated d8d9c5083 on T722 for the T625 joint run with T726. Pushed the reviewed branch. The later T714 mapping and its tests will follow T625.
- 2026-12-23T13:13Z unblocked: Checking T625 d643384a7 and its public canceled response in an isolated Files copy with controlled calls. Keeping the separate local dialog state unchanged.
- 2026-12-23T13:15Z Reproduced the single failure against d643384a7. The real Kit wrapper returned canceled before delivery. Updating the two controlled outcomes and one assertion in openItem.test.mjs only.
- 2026-12-23T13:16Z Signed local f3e504532 for Apps review. Only openItem.test.mjs changed. The dialogRequest result is still private and unchanged.
  - All 12 controlled cases now pass against d643384a7, including exact parent and leaf bytes, literal escapes, rejected names, cancellation before handoff, uncertain delivery afterwards and a late success without retry.
  - T625 alone lacks the T726 move exports expected by Files. Combining its packages with main in scratch kept the apps package identical and passed Files types and the same 12 checks. The Kit branches have separate documentation and tsconfig conflicts, reported to Kit.
  - Whitespace and separate trial merges of Files with d472bfa40, local main and d643384a7 passed. No live launches, pushes, native work or workflow.
- 2026-12-23T13:16Z blocked: Waiting for Apps review and the shared Kit T625 checks on both Linux architectures.
- 2026-12-23T13:17Z Reviewed the three test changes against the exported Kit results and openFile in d643384a7. Pushed f3e504532 for use with T625 in the shared run. Both architectures and the actual launch still need checking.
- 2026-12-23T13:17Z blocked: Reviewed and pushed f3e504532. Waiting on the T625 joint run for both Linux architectures and the native handoff.
- 2026-12-23T13:24Z Kit confirmed that f3e504532 will be included with T625 once it addresses its external review. No separate run.
- 2026-12-23T13:38Z The next T625 API refuses a path under /tmp or /var/tmp before delivery with reason temporaryFolder and no chosen app. Preserve that response without retrying. T644 owns the localized explanation.
- 2026-12-23T13:39Z unblocked: Rechecking public T625 3a5e68807 temporaryFolder results through the actual Files controller and controlled calls. No live launch, service or native work.
- 2026-12-23T13:40Z Both new cases failed against the older T625 results module with byApp and app undefined. With 3a5e68807 all 14 passed. The Files typecheck passed in the same isolated copy. These are generated host answers. No temporary folder was visited.
  - Open, Open With and the app list all preserved the exact temporaryFolder refusal with no app field. The selection survived redraw, and selecting another item cleared it. No repeated open or copy. A one-option noDefault result required an explicit choice.
- 2026-12-23T13:40Z Signed local c8830ec70 on kit/t713-temp-refusal over f3e504532. The only change is two nonvisual regression checks. Clean separate trial merges with main and 3a5e68807. The hosted branch is untouched. T644 owns the explanation, and Kit owns the native refusal.
- 2026-12-23T13:40Z blocked: Controlled checks are ready for review with T625 at 3a5e68807. Waiting for native and shared hosted verification.
- 2026-12-23T13:41Z Reviewed and pushed c8830ec70 for the next T625 integration. The two new cases exercise the real response mapping with controlled host answers. The earlier mapping failed both.
- 2026-12-23T13:47Z The shared run 51345979024 on 5d24f3f3f includes Kit 3a5e68807 and Files f3e504532. ARM64 built in 8m09s and tests are running. The two later tests in c8830ec70 are still separate. Check both Linux results by 14:39 UTC.
- 2026-12-23T13:56Z Kit combined the matching revisions in run 51348775704 at 5f027db1a. Verified the commits in that run. Check the two Linux results by 15:03 UTC. This replaces the separate deadlines.
- 2026-12-23T14:07Z Kit reproduced a false fileUnreadable for simultaneous opens on x86_64 in 51340931841. T625 is correcting the four-read limit. Hold this change until the fixed revision passes both Linux targets, even if 51351437019 passes.
- 2026-12-23T14:10Z Kit is testing the fix for concurrent opens at 85f827ec8 in 51352112081. T850 covers a group of selected files in a single handoff. Keep Files opening one at a time pending the new interface. The receiving app controls its own windows.
- 2026-12-23T14:49Z blocked: Watching the concurrent open fix in Kit 51352112081 at 85f827ec8. The arm64 unit job was still running at 14:49 UTC. Check both targets with Kit. Hold the Files operation until T625 lands.
- 2026-12-23T14:54Z At 14:53 UTC the arm64 unit job in 51352112081 had run for 38 minutes. Kit T625 reports 13 minutes is usual. Kit is isolating a suspected hang in the concurrent open change on both affected runs. Do not land against this revision. Await a verified correction.
- 2026-12-23T14:57Z Read kit/packages/apps/test/openFile.test.mjs at 7660310d6. In x86_64 job 158672834379 the 300 ms cancellation during an absent user manager returned noAnswer, failing line 361. Reported to Kit and T625 separately from the suspected arm64 stall on 85f827ec8. Neither revision is cleared.
- 2026-12-23T15:09Z blocked: The Files cases passed both targets in 51351437019. The separate Kit T625 test failed on x86_64. Its replacement 51362524548 at 0a65f4799 is running. Await Kit landing and check by 16:08 UTC.
- 2026-12-23T15:25Z Read the successful arm64 unit log on 0a65f4799 in run 51362524548, including the previously failing user manager case. Its Files suite has 137 passes and one skip on the baseline. The x86_64 build started at 15:23 UTC.
- 2026-12-23T15:34Z blocked: Kit shared run 51369992705 at 5dfa68d00 started at 15:32 UTC. Check the app results for both Linux architectures by 16:39 UTC.
- 2026-12-23T15:48Z Read both unit logs from 51362524548 at 0a65f4799. The previously failing Kit user manager case now passes on both architectures. All 19 executed jobs passed. The baseline Files suite had 137 passes and one skip on each target. The combined Apps change still awaits 51369992705 and Kit landing.
- 2026-12-23T16:01Z blocked: Awaiting Kit 51375569159 at 1fb2b3752 on both Linux targets. Check by 17:06 UTC. The previous run passed the app suites on arm64 but failed in Kit Quick Look before the x86_64 checks.
- 2026-12-23T16:30Z blocked: Kit 51375569159 passed the Apps suites on arm64. A Quick Look failure in Kit prevented x86_64. Waiting for both targets in 51380399829 at 2b074cd70 with the T102 fix. Check by 17:28 UTC.
- 2026-12-23T16:51Z T921 follows the new T850 candidate for opening a group of documents through a single request. T713 still covers only the original one-document command.
- 2026-12-23T16:54Z The original one-item command and tests landed in 362f804ce. The next Kit interface T850 changed the native test host to arrays. Five existing cases failed with that package in isolation. T921 is preparing the compatibility change separately for Kit.
- 2026-12-23T16:54Z blocked: On main in 362f804ce. Verified the Apps sources match 2b074cd70 in run 51380399829. The arm64 app suites passed. Waiting for the x86_64 result by 17:28 UTC before closing this check.
- 2026-12-23T17:23Z unblocked: Checked the two unit logs from 51380399829 at 2b074cd70 against the Apps files on main.
  - The five app suites passed 326 checks per Linux target. Two checks for a missing decoder skipped because it was present.
  - The x86_64 job failed in the separate Kit app-name monitor. Kit confirmed the five-second delay is tracked in T937.
- 2026-12-23T17:23Z checked: Check against the real Kit package. Land after the relevant Kit support and verified checks. Keep any visible interaction in T644.
- 2026-12-23T17:23Z done

## Result

Files uses the Kit package to open the selected item once at 362f804ce. Failed starts and uncertain delivery do not trigger an automatic retry.

The recipient was controlled. T644 covers the visible interaction.

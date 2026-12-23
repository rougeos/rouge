---
id: T967
title: Files — Use Kit’s Back and Forward commands
status: done
owner: Files commands agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:40Z
parent: T117
---

## Goal

Adopt the shared commands from T548 in the existing Files browser. Keep the same shortcuts and handler behavior. Check the affected app against the updated build checks.

## Done when

- [x] Keep one definition of each command and no duplicate bindings. Check previous and next locations, unavailable history and native command dispatch with the existing Files tests. Leave swipe behavior in Kit.
- [x] Review the patch against Kit’s change notes. Verify both targets and the landing on main. Document any limitations on mouse tests.

## Log

- 2026-12-23T18:31Z started
- 2026-12-23T18:32Z At 3703f545c the Kit standard commands provide the existing Mod bracket shortcuts. STANDARD_ALTERNATES includes only Redo. Imported the commands directly for the Files toolbar and shortcut table, leaving handlers intact. Files still uses its fixed kit.minSize, supported by T439.
- 2026-12-23T18:34Z The primary changes passed type checking, the Kit build with no warnings and the existing navigation and window tests. On Linux arm64 47 passed and a native rename test skipped. On macOS 44 passed and four Linux cases skipped. A headless probe used the real Files toolbar, navigation hook and Kit CommandWindow with fake input listeners. One Back and one Forward handled brackets, navigation callbacks and toolbar controls, and did nothing at history limits. Native mouse routing remains a Kit check.
- 2026-12-23T18:34Z Kit added the Alt arrow alternates in 931768323 on a separate branch. An isolated follow-up on that Kit code passed the same build and type checks. The headless probe confirmed that the two alternates navigated only on the non-Mac keymap and that the primary labels did not change. Keeping this addition separate for the joint tree.
- 2026-12-23T18:34Z Reapplying the primary patch and then the alternate to clean source copies produced exactly the tested files. The alternate also passed 47 Linux arm64 navigation and window cases with one unrelated native rename skipped. Physical mouse, focus in a native text field, x86_64 and full workflow checks are pending.
- 2026-12-23T18:34Z blocked: Waiting for Apps review of the primary change and the optional follow-up for Kit 931768323. Native checks remain with Kit.
- 2026-12-23T18:34Z Signed primary only as a27d7f1c2f4928e3784891e404c6a357ff36e8c7 on 3703f545c. The committed diff matches the reviewed patch byte for byte. The alternate is held separately until its dependency lands.
- 2026-12-23T18:34Z Checked the reviewed patch and signature of a27d7f1c2. The toolbar uses the shared command objects. Sent to Kit for inclusion after T548. The separate Alt arrow bindings need Kit 931768323.
- 2026-12-23T18:34Z blocked: Waiting on joint checks and Kit’s integration of common alternate keys. Live mouse behavior in Files remains unverified.
- 2026-12-23T18:43Z Verified that Kit included the reviewed patch at 887430210 in kit/base-d. Kit plans to add the alternate arrows once the shared commands pass their checks.
- 2026-12-23T18:43Z blocked: Waiting for the shared alternate shortcuts and Kit checks on both Linux targets.
- 2026-12-23T18:44Z The T548 alternate shortcuts are available on 1b68b3563 with our earlier Files change. Rechecking the two shared alternates on that tree. The existing Mod shortcuts remain.
- 2026-12-23T18:44Z unblocked
- 2026-12-23T18:44Z The Kit joint tree now includes both primary changes. Verifying the approved Alt arrow follow-up on that exact base.
- 2026-12-23T18:45Z Signed 1703eb1dfd4a81ba6e86e74938124dadc4394c3d on joint 1b68b3563 after checking the exact approved hash. Only commands.ts changed. Committed diff matched byte for byte.
  - Both headless keymaps, navigation callbacks, disabled history, toolbar, type check and build passed. The Mac test set passed 44 with four Linux-only skips. No push.
- 2026-12-23T18:45Z blocked: Awaiting Kit joint checks and coordinator landing.
- 2026-12-23T18:45Z Verified the signed commit 1703eb1df against the approved change. The two alternate arrow keys use Kit on Linux. The macOS bindings stay as before. Sent to Kit for the next joint run.
- 2026-12-23T18:45Z blocked: Waiting for the joint workflow with the shared shortcuts. Test the physical mouse separately with the installed app.
- 2026-12-23T18:59Z Verified that cb51f8ab5 in Kit's 3818613bc includes 1703eb1df with the same patch. The main shortcuts and their Linux alternatives are now together for the next run.
- 2026-12-23T19:05Z Kit confirmed the fourth run can include both history changes. It may land after arm64 and macOS pass. Check both Linux results before closing.
- 2026-12-23T19:37Z Verified the Files and Store sources in Kit 87ea5bb0b. The Files tree matches 3818613bc and the Store matches 756657790. Kit run 51420238207 is in progress. Check arm64 by 20:12 UTC and both targets by 20:44 UTC.
- 2026-12-23T19:37Z blocked: Waiting for the joint Kit checks and landing. Verify both Linux unit logs before closing.
- 2026-12-23T19:53Z Kit run 51420238207 failed the macOS window size check. Importing PIL in the test failed before any window measurement. Sent the job log to Kit. Linux checks and integration remain open.
- 2026-12-23T20:00Z Kit isolated the macOS failure to an import in the test. Reviewed the correction in 6bb7cd744. Kit is running that check separately while the Linux jobs continue.
- 2026-12-23T20:07Z Read arm64 job 158892355876 at 87ea5bb0b. All 435 executed Apps tests passed. One missing-helper case each in Files and Preview was skipped because the helper was present. Files passed 373 including navigation. This job does not verify a physical mouse.
- 2026-12-23T20:07Z Correction to my total above. Including the Task Manager check, 436 Apps tests passed of 438 listed. The breakdown is Store 22, Files 373, Preview 26, Settings 14 and Task Manager 1. The two skips are unchanged.
- 2026-12-23T20:09Z Verified that the Files and Store sources on main at 8297f3d5e match 87ea5bb0b in run 51420238207. The arm64 unit log is checked. Waiting for the x86_64 log before closing.
- 2026-12-23T20:40Z unblocked: Rechecked the Apps trees on main at 8297f3d5e against 87ea5bb0b and both Linux unit logs. The affected app checks passed on both targets.
- 2026-12-23T20:40Z On 51420238207 the x86_64 unit job 158915020437 matched arm64 job 158892355876. All 13 navigation, five installed-app controller and 22 Store checks passed on each target. Each ran 436 Apps tests with two additional missing-helper cases skipped because a helper was present.
  - The full workflow failed. Kit owns the macOS PIL import and a separate x86_64 test of starting a second copy of a packaged app. Sent the JSON read error from job 158915020575 to Kit. This is not an installed-app result.
- 2026-12-23T20:40Z checked: Keep one definition of each command and no duplicate bindings. Check previous and next locations, unavailable history and native command dispatch with the existing Files tests. Leave swipe behavior in Kit.
- 2026-12-23T20:40Z checked: Review the patch against Kit’s change notes. Verify both targets and the landing on main. Document any limitations on mouse tests.
- 2026-12-23T20:40Z done

## Result

The Files toolbar and shortcuts now share Kit’s Back and Forward commands on main. Headless checks covered menu dispatch, both keymaps and history limits. The installed mouse check remains open.

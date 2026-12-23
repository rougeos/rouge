---
id: T968
title: Files — Start an installed app from the shared desktop list
status: done
owner: Files apps agent
area: apps
created: 2026-12-23
updated: 2026-12-23T20:40Z
parent: T771
---

## Goal

Provide the nonvisual controller for the installed rows in the Apps location. Use the shared Apps list and Kit’s startApp. Dispatch an explicit action in its original call so the desktop can use the press. No scanning folders or waiting on a second registry.

Keep T771’s design, icons on the screen, real launches, retained data, removals and data access separate. Do not infer an uninstall from an absent row.

## Done when

- [x] Use one visible row per listed canonical ID. Distinguish missing, empty, changing and unavailable lists. Cover aliases, identical labels, rename, disappearance, late responses and a built-in app.
- [x] Exercise activation, start, refusal, missing app, cancellation, failure and unknown delivery with a controlled host. An uncertain launch must never repeat by itself. A stale action must never start another item.
- [x] Review controller and tests on both Linux targets and check the landing. Keep the installed check in T771.

## Log

- 2026-12-23T18:34Z started
- 2026-12-23T18:36Z Reviewed apps.names and startApp at af661f053. Keeping selection in the caller, with a launch by the exact row from the current list so onOpen can act before a selection redraw. The result names its originating ID. Using the Kit source and host boundaries for generated tests.
- 2026-12-23T18:37Z A first run passed all 35 Files app-launch and document-opening tests and type checking. A synthetic source supplied the real Kit reader. The controlled host received the exact ID synchronously once per press. Starting a different row retired the older cancel action and its reply. A launch given up after dispatch kept noAnswer even after late success.
- 2026-12-23T18:38Z Added a regression for a disappearance and return of the same ID before React renders. The old reply first survived that case. A single Kit watch now retires it on the missing report. The regression passes, including a held start callback invoked before the next render.
  - Type checking passed. All 36 app and document launch tests passed on macOS. The same tests plus the removal checks passed on Linux arm64, 45 total. All launches used a fake recipient. No UI, icon decoding or installed behavior was exercised.
- 2026-12-23T18:38Z checked: Use one visible row per listed canonical ID. Distinguish missing, empty, changing and unavailable lists. Cover aliases, identical labels, rename, disappearance, late responses and a built-in app.
- 2026-12-23T18:38Z checked: Exercise activation, start, refusal, missing app, cancellation, failure and unknown delivery with a controlled host. An uncertain launch must never repeat by itself. A stale action must never start another item.
- 2026-12-23T18:38Z blocked: Waiting for Apps review of the unsigned controller and tests. Linux x86_64 and joint landing remain open. T771 retains the actual installed check.
- 2026-12-23T18:39Z Signed d1327390e9148502168c81c1ff92ea6dc55cc9dc on af661f053. Verified the two-file commit against the reviewed patch byte for byte and confirmed its SHA-256. The worktree is clean. No push or workflow started.
- 2026-12-23T18:39Z blocked: Awaiting the joint run and coordinator landing. T771 retains the installed launch check.
- 2026-12-23T18:39Z Reviewed the controller and tested cases against the shared Kit source and startApp. Verified the signed patch at d1327390e. Asked Kit to include it after the current run. A disappearing app retires its outstanding reply even when the same ID returns before the next render.
- 2026-12-23T18:43Z Confirmed a matching patch in kit/base-d at 1e7f0da11. This tree is still being assembled.
- 2026-12-23T19:05Z Confirmed 1e7f0da11 is in Kit 3818613bc with identical changes. Kit will include it in the fourth run and we will check both Linux results before closing.
- 2026-12-23T19:37Z Verified the Files and Store sources in Kit 87ea5bb0b. The Files tree matches 3818613bc and the Store matches 756657790. Kit run 51420238207 is in progress. Check arm64 by 20:12 UTC and both targets by 20:44 UTC.
- 2026-12-23T19:37Z blocked: Waiting for the joint Kit checks and landing. Verify both Linux unit logs before closing.
- 2026-12-23T20:07Z Verified all five installed-app controller checks in the arm64 log of 51420238207 at 87ea5bb0b. Files passed 373 with one unrelated missing-helper skip. Still awaiting x86_64 and landing.
- 2026-12-23T20:09Z Verified that the Files and Store sources on main at 8297f3d5e match 87ea5bb0b in run 51420238207. The arm64 unit log is checked. Waiting for the x86_64 log before closing.
- 2026-12-23T20:40Z unblocked: Rechecked the Apps trees on main at 8297f3d5e against 87ea5bb0b and both Linux unit logs. The affected app checks passed on both targets.
- 2026-12-23T20:40Z On 51420238207 the x86_64 unit job 158915020437 matched arm64 job 158892355876. All 13 navigation, five installed-app controller and 22 Store checks passed on each target. Each ran 436 Apps tests with two additional missing-helper cases skipped because a helper was present.
  - The full workflow failed. Kit owns the macOS PIL import and a separate x86_64 test of starting a second copy of a packaged app. Sent the JSON read error from job 158915020575 to Kit. This is not an installed-app result.
- 2026-12-23T20:40Z checked: Review controller and tests on both Linux targets and check the landing. Keep the installed check in T771.
- 2026-12-23T20:40Z done

## Result

Files can request a launch by the current desktop ID. The controller on main rejects stale actions and never repeats an uncertain launch. Both Linux suites passed with a controlled host. T771 retains the installed check.

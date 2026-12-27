---
id: T1072
title: Files — Enter the selected folder before submitting a Save draft
status: done
owner: Files session agent
area: apps
created: 2026-12-23
updated: 2026-12-23T23:18Z
parent: T659
---

## Goal

In the chooser trial, confirming a selected folder in Save could submit the draft in the current folder. Calling navigation immediately after selecting the row could also leave the person in place.

Route folder activation and confirmation through the committed selection. Keep editing the Save name separate from navigating into a selected folder. Work on controller behavior while T659 waits on design.

## Done when

- [x] Enter a single selected folder from Open or Save with the default action or row activation. Recheck a linked folder. No folder activation can submit a name or grant a folder.
- [x] Keep the draft on entry. Return focus to the name or edit it to clear a navigation selection. Require fresh evidence for Save and Replace. Ignore stale actions, changed targets and cancellations.
- [x] Check the controllers together with the request adapter on generated files. Retain the real Table and installed desktop checks for T659. Verify on both Linux targets before landing.

## Log

- 2026-12-23T21:56Z started: Replaying ordinary folder activation and Save name handling with the signed T943 controller and T1069 adapter. Keeping the presentation and desktop route unchanged.
- 2026-12-23T21:57Z Replayed the signed T943 and T1069 sources together under Linux arm64 with generated files. The ordinary-folder default submitted the Save draft to its current folder. A link stayed selected after a name-only update.
  - Kit T947 and T1001 call selection before row activation in one turn. Return belongs to the default action. Both paths need the same guard on the committed selection.
- 2026-12-23T22:00Z Added five focused checks on folder entry, the name field, mixed and superseded selections, delayed visits, cancellation and Replace. All five failed on the previous controller and pass on the change. Files types, structure and 150 focused arm64 tests passed.
  - The controller defers folder navigation only. A presenter must check the original gesture time in the live dialog before dispatching an activation or confirmation. A later selection commit cannot authorize Save.
- 2026-12-23T22:02Z Final four-file change on kit/t1072, base 361dae88f, has binary diff SHA-256 8d423f1926a556d09e29c51a3d7eb5ee3a5cd79e1860ed31459ee2d9a26935e8. A sixth check protects the requirement for an explicit confirmation after file selection.
  - All 151 focused checks and Files types and structure passed on Linux arm64. With signed T1069 at 46a4d2997, all 157 focused checks and 19 generated adapter cases passed. A later Save pinned the exact entered folder, including a non-text byte name. A retargeted link stayed put and pinned nothing.
  - The trial used a real session and native identity reads with controlled Table events, linked-folder and pin answers. No live grant or design changes. Actual input timing, Table and desktop verification remain open.
- 2026-12-23T22:02Z checked: Enter a single selected folder from Open or Save with the default action or row activation. Recheck a linked folder. No folder activation can submit a name or grant a folder.
- 2026-12-23T22:02Z checked: Keep the draft on entry. Return focus to the name or edit it to clear a navigation selection. Require fresh evidence for Save and Replace. Ignore stale actions, changed targets and cancellations.
- 2026-12-23T22:02Z blocked: Waiting for Apps review and Kit verification on both Linux targets. T659 retains the design and installed chooser checks.
- 2026-12-23T22:03Z unblocked: Apps approved the unchanged review patch after the combined replay. Rechecked sources and the binary diff before signing.
- 2026-12-23T22:03Z Signed 475431020ee15ac7a610fc4748900c077fc95891 locally on kit/t1072 with parent 361dae88fc02d81cf4dfd58d5f9935a3f809e30f. Verified the signature, all tested source hashes and the clean worktree. No push.
  - The committed four-file binary diff is byte-for-byte identical to the review patch with SHA-256 8d423f1926a556d09e29c51a3d7eb5ee3a5cd79e1860ed31459ee2d9a26935e8.
- 2026-12-23T22:03Z blocked: Waiting for joint Kit verification on both Linux targets. Real Table, input timing, design and installed desktop checks remain with T659.
- 2026-12-23T22:03Z Apps repeated all 157 tests with T1069 and 19 handoff cases on Linux arm64. Verified the signed four-file patch at 475431020 and sent it to Kit. A delayed action can only enter a folder. Saving there needs a fresh action.
- 2026-12-23T22:14Z Verified the full Apps tree on kit/joint-e2 at d04917fda against the reviewed 00451779d and 475431020 combination. T943, T1069 and the folder fix are present. Kit will report both workflows before landing.
- 2026-12-23T22:15Z Kit workflow 51450202634 is running on d04917fda. The plan includes arm64 and x86_64. Desktop workflow 51450207748 is separate. Kit will report both before landing.
- 2026-12-23T22:39Z Read the successful desktop job list from 51450207748 at d04917fda. The Apps trees match between that revision and the proposed f7c7c3a09. The intervening compositor changes affect checks, a comment and the proposal.
  - The separate Kit workflow 51450202634 is still running. Keep Linux verification open until its two unit logs are available.
- 2026-12-23T22:42Z Read unit job 158994356154 on d04917fda. Linux arm64 passed 442 Files tests, including the selected folder refusing Save and Replace in the parent. The missing-helper test skipped. All five Apps suites passed 544 tests in total with two skips. Still waiting for x86_64.
- 2026-12-23T22:46Z Verified the Apps tree on main at b93445ce6 matches d04917fda from 51450202634. All arm64 jobs passed. The x86_64 build was in progress at 22:45 UTC. Keeping verification open.
- 2026-12-23T22:55Z The previous full comparison took 68 minutes, with the x86_64 checks after arm64. The next follow-up for 51450202634 is at 23:30 UTC if those results have not arrived. Continuing the Save checks independently.
- 2026-12-23T23:18Z On main in f220667de. The Apps tree at b93445ce6 matches d04917fda from Kit run 51450202634. Verified 442 Files tests passed on each Linux target in jobs 158994356154 and 159013598321.
  - The same 65 Home and lifetime checks passed on each architecture. One macOS-only helper test skipped on each Linux target.
- 2026-12-23T23:18Z checked: Check the controllers together with the request adapter on generated files. Retain the real Table and installed desktop checks for T659. Verify on both Linux targets before landing.
- 2026-12-23T23:18Z done

## Result

The chooser enters the selected folder before offering to save there. It keeps the draft and avoids sending it to the parent. T659 retains the real table and installed checks.

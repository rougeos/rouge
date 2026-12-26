---
id: T950
title: Files — Check a failed window refresh while a rename finishes
status: done
owner: Files window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T19:35Z
parent: T903
---

## Goal

A successful rename or new folder selects its result only if the person has not moved on. The live window query can fail while handling a committed change. Check whether that can hide a visit to another folder or prevent other views from hearing about the change.

Kit T514 isolates a reader error from a saved write. Verify Files’ own subscribers under that behavior. A logged reader failure must never prompt a duplicate filesystem operation.

## Done when

- [x] Simulate an external update during a pending edit, an error while reading the new row and a subsequent recovery. Check both selection and notification. Report whether a stale update is possible.
- [x] Keep a saved change separate from a failed observation. Check ordinary navigation, sort-only changes, cancellation and a second reader. If a change is needed, review the regression test and run both Linux targets.

## Log

- 2026-12-23T17:56Z started
- 2026-12-23T17:57Z Reproduced two failures against Kit 41b4f6681. A query fault on a real second connection’s visit away suppressed the next listener, and a return to the original values let the pending rename select its result.
  - A separate folder creation on a reopened window persisted the new selection but returned notSaved because it reread the failed query after the commit. Both deterministic regressions failed on the unmodified Files code.
- 2026-12-23T17:59Z Files now stops following a pending edit when the row cannot be read. Readable sort changes still preserve it. LiveDb isolates each subscribed reader. A local reveal isolates its readers too. A third regression showed that revealing unchanged saved names could report notSaved after a reader threw.
  - The focused Files types passed. Window state tests passed 30 on macOS with three skips, and 32 on Linux arm64 with one skip for the native addon. Includes cancellation, ordinary selection, sort, recovery and a true failed selection write. The tests count each delayed operation once. No Kit changes or retries.
- 2026-12-23T17:59Z checked: Simulate an external update during a pending edit, an error while reading the new row and a subsequent recovery. Check both selection and notification. Report whether a stale update is possible.
- 2026-12-23T17:59Z blocked: Unsigned Files change ready for Apps review. Native checks on both Linux targets remain with the coordinator.
- 2026-12-23T18:00Z started
- 2026-12-23T18:00Z Review found that the sidebar still groups its listeners in one callback. Requested the same failure check for a second width reader and a check against Kit’s handling of runaway writes.
- 2026-12-23T18:00Z Review reproduced the same failure in the sidebar. When the first reader threw, the second missed the resize. A separate controlled exception also confirmed that a local reveal must propagate Kit’s errors for unbounded writes.
- 2026-12-23T18:00Z unblocked
- 2026-12-23T18:01Z Sidebar and navigation now use one subscription helper. Each database reader gets Kit isolation, while local selection reveals preserve T514’s explicit exception for errors that stop unbounded writes. Simulated those errors through restore, update and edit, without an actual loop.
  - The sidebar regression passes synchronously, including unsubscribe and finish. Files types passed. Window state tests passed 32 on macOS and 34 on Linux arm64. Three platform skips on macOS and one native module skip on Linux. Revised unsigned change ready for review.
- 2026-12-23T18:01Z blocked: Waiting for Apps review and the combined native checks on both Linux targets.
- 2026-12-23T18:02Z Kit confirmed the reader guard is private. Requested a shared way to preserve the loop error for local reveals, restores and edits. This keeps React’s error text out of Files.
- 2026-12-23T18:02Z blocked: Waiting for Kit T514 on sharing the loop check before signing. Both Linux checks still required.
- 2026-12-23T18:04Z Kit agreed to share a reader notification function that preserves errors for runaway updates. The revised local proof fixed the sidebar. Use Kit’s guard when available before signing.
- 2026-12-23T18:06Z Kit shared tellReaders in ccbe1f4d7. Requested the Files integration on that version with the original regressions and the sidebar case.
- 2026-12-23T18:07Z unblocked
- 2026-12-23T18:08Z Revised on Kit ccbe1f4d7. Files now uses the public tellReaders guard for navigation, sidebar and local reveals. Restoration catches failed observations before notification, leaving loop errors to Kit. The original edit catch still separates selection write failures from completed filesystem work.
  - Direct Node imports cannot parse the Kit constructor in strip-only mode. The two affected test files now load FilesWindows through their existing bundles. Files types passed. Window state, Quick Look, navigation and launches passed 73 on macOS and 76 on Linux arm64, with five and two skips respectively.
- 2026-12-23T18:08Z blocked: Revised unsigned change ready for Apps review and joint Linux native checks.
- 2026-12-23T18:08Z Signed 19740e5dfa99a6b7adc8187ab1e8a0870335377f on kit/t950-files-reader. Compared the three-file diff with the approved patch before and after the commit. No push or workflow. Joint Linux checks still required.
- 2026-12-23T18:08Z Reviewed the change on Kit ccbe1f4d7. A failed observation clears the pending selection before it can hide a visit away. The sidebar, local reveals and main readers share Kit’s error handling.
  - Verified the focused logs. The Linux arm64 run passed 76 checks with two native skips. The macOS run passed 73 with five skips. Approved the three files for signing.
- 2026-12-23T18:08Z Verified 19740e5df is signed, sits on ccbe1f4d7 and matches the approved three-file change. Sent it to Kit for the shared run after T514.
- 2026-12-23T18:08Z blocked: Waiting for joint native checks with Kit T514 on both Linux architectures.
- 2026-12-23T18:13Z blocked: Kit included the reviewed change in kit/joint-c1. Waiting for the run ID and checks on both Linux targets.
- 2026-12-23T18:40Z Confirmed the reviewed change in Kit run 51407557066 on kit/joint-c2 at 3703f545c. The run began at 18:31 UTC. Check both Linux targets before closing.
- 2026-12-23T18:40Z blocked: Waiting for the results of Kit run 51407557066 and the landing. Check by 19:31 UTC.
- 2026-12-23T19:02Z Read the arm64 unit log of 51407557066 on 3703f545c. Files passed 368 checks. The missing-helper case skipped because the helper was available. The x86_64 build has started.
- 2026-12-23T19:33Z unblocked
- 2026-12-23T19:33Z Read both unit logs from 51407557066 at 3703f545c. On each Linux target Files passed 368 checks and skipped the one for a missing picture helper. All five app suites passed 427 checks per target. Sent Kit the approval to land. Compare the Files tree on main before closing.
- 2026-12-23T19:33Z checked: Keep a saved change separate from a failed observation. Check ordinary navigation, sort-only changes, cancellation and a second reader. If a change is needed, review the regression test and run both Linux targets.
- 2026-12-23T19:33Z blocked: Waiting for Kit to land the approved joint tree on main.
- 2026-12-23T19:35Z unblocked
- 2026-12-23T19:35Z done

## Result

A failed read after saving window state no longer overwrites a later selection. Recovery keeps the last confirmed change.

Landed in 9535bd17f. The Files tree at 4412a5210 matches run 51407557066 on both Linux targets.

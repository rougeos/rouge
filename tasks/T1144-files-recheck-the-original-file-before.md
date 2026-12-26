---
id: T1144
title: Files — Recheck the original file before carrying out a delayed rename
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T05:06Z
parent: T634
---

## Goal

Keep the original window, visit, parent folder and chosen item with a rename that waits. Use the existing Files and Kit identity checks for a local move. Refuse a stale choice before making the change. Never replace a destination.

Apply the findings of T1143 to the nonvisual writer only. Keep the T634 design isolated and the current browser read-only.

## Done when

- [x] Check replacement under the same name, another visit to the same folder, a competing destination, successful changes, conflicts and no usable identity. Preserve byte names and the selection behavior of T715.
- [x] Cover a completed change whose result cannot be confirmed. Keep it completed without an automatic retry or undo. Document the final limits of the check.
- [x] Review the change and run the relevant Linux checks on both architectures before landing.

## Log

- 2026-12-24T01:11Z started: Reviewing the writer for a delayed rename using the existing Kit move and Files transfer checks.
- 2026-12-24T01:12Z Tracing the stored visit and the pinned move path in a separate Files worktree. Requested T1143’s concrete cases. The browser and the T634 sample stay unchanged.
- 2026-12-24T01:14Z T1143 reproduced the name-only write against a replacement, even with an unchanged row. A hard link can also match the original item inside a replacement folder.
  - Capture the listing and both identities at the start. Keep the visit guard through confirmation and reuse the original evidence after a collision. No other caller needs the unguarded low-level rename.
- 2026-12-24T01:17Z Removed the unused name-only rename path. Editing now starts an identity read and supports dismissal during the read or before handoff. A clash permits correcting the target on the same capture. Reused the transfer postcheck. The first focused run passed 79 checks with 51 Linux or native skips. Adding regression cases before review.
- 2026-12-24T01:18Z Replayed a conflict, a corrected request after source replacement, a replaced parent with a hard link and a successful in-place edit using Kit’s existing module on generated APFS files. All behaved as intended. The writer still defaults to Linux only.
  - The first run hit ESTALE when old file-watch events raced the fixtures. Suppressing watches in only these cases made the delayed proof and handoff deterministic. The focused second run passed eight cases, four Linux-only skips.
- 2026-12-24T01:21Z Files types and whitespace passed. The four focused test files had 117 passes, zero failures and 51 Linux or native skips in 14.3 seconds. The generated APFS trial also confirmed the original item could move away and back before submission. Byte-key selection passed with controlled calls. Real raw-name checks remain on Linux.
  - No listeners or handles are kept across the prompt. Selection, navigation, a new edit and dismissal retire the request. Only the verified destination can be selected. A completed move remains final if the destination changes or the follow-up read fails.
  - Kit’s source comparison and exclusive rename are separate system calls. A source or path may change in that gap. The open directory stays pinned, and an existing destination cannot be overwritten. No fallback or undo.
- 2026-12-24T01:21Z checked: Check replacement under the same name, another visit to the same folder, a competing destination, successful changes, conflicts and no usable identity. Preserve byte names and the selection behavior of T715.
- 2026-12-24T01:21Z checked: Cover a completed change whose result cannot be confirmed. Keep it completed without an automatic retry or undo. Document the final limits of the check.
- 2026-12-24T01:22Z Reviewed the writer, window state and regression cases. Signed local 80a23785f. The joint build has also changed the folder constructor and window tests. Reconcile those two files before submitting to Kit.
- 2026-12-24T01:22Z Applying the reviewed Files delta from 80a23785f in a separate worktree based on cce66ee2b. Preserving TransferHost and the newer window checks.
- 2026-12-24T01:25Z Integrated only the five reviewed Files paths on cce66ee2b. Kept the joint TransferHost constructor argument, selection and data-folder tests, and checked all FolderCache callers.
  - Files types and staged whitespace passed. Four focused test files ran in 12.4 s. 120 passed, 52 skipped, none failed.
  - The joint tree has no matching local Mac module. The APFS case passed only on the earlier base. Linux directory pins and native byte-name cases still need both target architectures.
- 2026-12-24T01:26Z Reviewed the integrated patch against the first version. It preserves the shared transfer handling, restored window cases and stable error listing. Signed local 34c13e606 on cce66ee2b and sent that version to Kit for both Linux targets.
- 2026-12-24T01:26Z blocked: Waiting for Kit to run the integrated rename checks on both Linux architectures and land them. The live browser remains read-only.
- 2026-12-24T01:27Z Kit included 34c13e606 in the seventh shared tree, with T891. Kit also saw clean types and passing focused checks with 52 skips on macOS. Both Linux architectures follow the sixth tree.
- 2026-12-24T02:50Z Verified that 44b5610e3 in kit/joint-g0 carries the reviewed 34c13e606 change. Applying the eleven Apps changes to main reproduced every Apps file at 5064ce351. The shared Linux checks are still pending.
- 2026-12-24T04:11Z In shared Kit run 51506102329 at 02425fd8d. Applied the 17 Apps changes to main separately and matched the complete Apps source tree. Arm64 was still running at 04:08 UTC. The x86_64 jobs follow it. T1212 tracks the joint follow-up.
- 2026-12-24T05:06Z unblocked
- 2026-12-24T05:06Z Landed as 71ce9d66a on main. Compared all of apps and kit at 3687a4105 with the tested 02425fd8d8. Both match. Read the arm64 and x86_64 results of 51506102329. Each passed 630 app tests and 65 Files window checks. Two tests for an absent decoder skipped on each.
- 2026-12-24T05:06Z checked: Review the change and run the relevant Linux checks on both architectures before landing.
- 2026-12-24T05:06Z done

## Result

Rename checks the file and its folder again after the naming prompt. A changed item or visit stops the write. A completed rename stays final even when the new entry cannot be confirmed.

The visible commands still depend on T634.

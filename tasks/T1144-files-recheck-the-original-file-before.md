---
id: T1144
title: Files — Recheck the original file before carrying out a delayed rename
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:22Z
parent: T634
---

## Goal

Keep the original window, visit, parent folder and chosen item with a rename that waits. Use the existing Files and Kit identity checks for a local move. Refuse a stale choice before making the change. Never replace a destination.

Apply the findings of T1143 to the nonvisual writer only. Keep the T634 design isolated and the current browser read-only.

## Done when

- [x] Check replacement under the same name, another visit to the same folder, a competing destination, successful changes, conflicts and no usable identity. Preserve byte names and the selection behavior of T715.
- [x] Cover a completed change whose result cannot be confirmed. Keep it completed without an automatic retry or undo. Document the final limits of the check.
- [ ] Review the change and run the relevant Linux checks on both architectures before landing.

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

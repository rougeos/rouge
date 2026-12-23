---
id: T950
title: Files — Check a failed window refresh while a rename finishes
status: in-progress
owner: Files window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T18:00Z
blocked: Unsigned Files change ready for Apps review. Native checks on both Linux targets remain with the coordinator.
parent: T903
---

## Goal

A successful rename or new folder selects its result only if the person has not moved on. The live window query can fail while handling a committed change. Check whether that can hide a visit to another folder or prevent other views from hearing about the change.

Kit T514 isolates a reader error from a saved write. Verify Files’ own subscribers under that behavior. A logged reader failure must never prompt a duplicate filesystem operation.

## Done when

- [x] Simulate an external update during a pending edit, an error while reading the new row and a subsequent recovery. Check both selection and notification. Report whether a stale update is possible.
- [ ] Keep a saved change separate from a failed observation. Check ordinary navigation, sort-only changes, cancellation and a second reader. If a change is needed, review the regression test and run both Linux targets.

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

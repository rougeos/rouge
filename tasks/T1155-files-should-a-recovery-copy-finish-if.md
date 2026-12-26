---
id: T1155
title: Files — Should a recovery copy finish if the app is removed or reinstalled?
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-24
updated: 2026-12-26T12:23Z
parent: T771
---

## Goal

A person confirms Show App Data, selects a large saved file and copies it to Documents. While the copy is running, the app is removed with its data or installed again. Decide when the original confirmation stops applying to that copy.

The check before a copy starts is separate. A changed installation closes the old view, and a copy must never switch to a different source or remove a document that has already appeared.

## Choice

You start copying a large video from Show App Data to Documents. Before it finishes, you remove the app and its data or reinstall the app. Should the video still arrive?

I recommend letting that copy finish from the original file you chose. This preserves an intentional recovery even if it was your last copy. The old view closes and any further copy requires a new confirmation.

Stopping it instead would mean the app service and Files have to agree on the final step before the video appears. Neither approach would delete a document already in Documents.

1. Let an authorized copy finish from the original file
2. Stop a pending copy if the installation changes or the app is removed

Lean: 1

## Answer

- 2026-12-26T12:05Z option 1: Let an authorized copy finish from the original file

## Done when

- [x] Record the owner’s choice alongside D525 and tell Kit and OS what is needed for the copy and removal operations.
- [ ] Keep the approved source pinned and the destination exclusive. Verify removal, reinstall, a conflicting name and a late cancellation against the chosen behavior.

## Log

- 2026-12-24T01:34Z started
- 2026-12-24T01:34Z asked: You start copying a large video from Show App Data to Documents. Before it finishes, you remove the app and its data or reinstall the app. Should the video still arrive? I recommend letting that copy finish from the original file you chose. This preserves an intentional recovery even if it was your last copy. The old view closes and any further copy requires a new confirmation. Stopping it instead would mean the app service and Files have to agree on the final step before the video appears. Neither approach would delete a document already in Documents. (1: Let an authorized copy finish from the original file; 2: Stop a pending copy if the installation changes or the app is removed)
- 2026-12-24T01:38Z OS agrees that the file opened at the start of a recovery copy can be read through the end. Even erasing the saved data moves its folder aside first. The owner choice remains open.
- 2026-12-26T12:05Z answered: option 1 (Let an authorized copy finish from the original file)
- 2026-12-26T12:08Z Owner, 26 December 2026
  - “Let an authorized copy finish from the original file”
  - Keep reading the original open file through removal or reinstallation. Close the old view, keep the destination exclusive and require fresh authorization for another copy.
- 2026-12-26T12:23Z checked: Record the owner’s choice alongside D525 and tell Kit and OS what is needed for the copy and removal operations.

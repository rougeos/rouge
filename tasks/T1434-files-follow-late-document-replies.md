---
id: T1434
title: Files — Follow late document replies across a save in the same folder
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:10Z
parent: T644
---

## Goal

T1432 handles the invalidated parent before Open. The folder cache may reuse rows for non-picture documents when a save replaces a file inside the same directory. Check whether an answer, chooser or retry could then act on a different file from the one opened. Distinguish the submitted action from a new press.

## Done when

- [ ] Compare a replaced text document, a replaced picture, an in-place edit and an unrelated edit, including a fresh listing that reuses the selected rows. Inspect named and unnamed refresh if available.
- [ ] Record what the single and group controllers show, what a subsequent press sends, and whether either controller can misdirect an action. Keep Q535 and post-submission access policy open.

## Log

- 2026-12-24T12:09Z started
- 2026-12-24T12:09Z T1432 compares the folder snapshot at submission while keeping jobs keyed to the rows. The cache may retain a text row after a rename over its name. I will compare held replies, callbacks from the old listing and new presses using separate recording steps.
- 2026-12-24T12:10Z The first 140 cases used real generated files and controlled named and unnamed watch notifications. Atomic text replacement changed the snapshot but kept the selected row object. Late status survived. Picture replacement retired the old row and reply. Both old chooser and retry callbacks refused the replacement.
  - A fresh Open can act on the new contents under the retained selection. Checking the short layout interval of late single-chooser answers separately.

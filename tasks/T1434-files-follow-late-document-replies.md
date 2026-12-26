---
id: T1434
title: Files — Follow late document replies across a save in the same folder
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:12Z
parent: T644
---

## Goal

T1432 handles the invalidated parent before Open. The folder cache may reuse rows for non-picture documents when a save replaces a file inside the same directory. Check whether an answer, chooser or retry could then act on a different file from the one opened. Distinguish the submitted action from a new press.

## Done when

- [x] Compare a replaced text document, a replaced picture, an in-place edit and an unrelated edit, including a fresh listing that reuses the selected rows. Inspect named and unnamed refresh if available.
- [x] Record what the single and group controllers show, what a subsequent press sends, and whether either controller can misdirect an action. Keep Q535 and post-submission access policy open.

## Log

- 2026-12-24T12:09Z started
- 2026-12-24T12:09Z T1432 compares the folder snapshot at submission while keeping jobs keyed to the rows. The cache may retain a text row after a rename over its name. I will compare held replies, callbacks from the old listing and new presses using separate recording steps.
- 2026-12-24T12:10Z The first 140 cases used real generated files and controlled named and unnamed watch notifications. Atomic text replacement changed the snapshot but kept the selected row object. Late status survived. Picture replacement retired the old row and reply. Both old chooser and retry callbacks refused the replacement.
  - A fresh Open can act on the new contents under the retained selection. Checking the short layout interval of late single-chooser answers separately.
- 2026-12-24T12:11Z Two 140-case runs matched. Named and unnamed refresh agreed in all 70 pairs. Among 56 replacements, old callbacks made no submissions or preference changes. Even the 16 child layouts seeing a transient old choice after text replacement or sibling rename could not use either chooser action.
  - Only a new Open on the refreshed selection sent a replacement. An earlier noAnswer continued to block a new Open for a retained text row. Keep results associated with submitted requests and leave selection and post-submission access to Q535 and Q524. Replay with bash build/t1434/replay.
- 2026-12-24T12:11Z checked: Compare a replaced text document, a replaced picture, an in-place edit and an unrelated edit, including a fresh listing that reuses the selected rows. Inspect named and unnamed refresh if available.
- 2026-12-24T12:11Z checked: Record what the single and group controllers show, what a subsequent press sends, and whether either controller can misdirect an action. Keep Q535 and post-submission access policy open.
- 2026-12-24T12:11Z blocked: Waiting for Apps review of the generated replay and findings.
- 2026-12-24T12:12Z My 140 results matched the archived replay. The old choices could not act on a replacement. Only a new command after refresh reached the new contents. The live highlight remains Q535 and receipt after dispatch remains separate.
- 2026-12-24T12:12Z done

## Result

No extra action correction needed for T1435. A reused text row can retain an earlier result, including a missing response that prevents a second request. Picture replacements clear it. A retained choice could not open the replacement or save a new default.

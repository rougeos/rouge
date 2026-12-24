---
id: T1437
title: Files — Check the original before reusing thumbnail pixels
status: in-progress
owner: Files picture agent
area: apps
created: 2026-12-24
updated: 2026-12-24T12:16Z
parent: T524
---

## Goal

Connect the existing visible-picture reader to an optional thumbnail source without choosing how long to keep entries. Keep the ordinary path intact with no source. A cache result must pass the same checks as a decode before a row can show it. T939 owns removal and budget policy.

## Done when

- [ ] Use the existing safe open, exact filename and folder, requested pixel bounds and facts of that opened file. Cover clean reuse, replacement, in-place edits, missing access, canceled reads and corrupt or unavailable entries. Never publish a rejected image or leak its handle.
- [ ] Keep decoding available after a miss. Verify no additional file work in the ordinary path. Exercise the actual controller using generated files and a temporary store, then report the focused checks and which step requires the pending policy. Do not turn on persistence or change a design.

## Log

- 2026-12-24T12:15Z started
- 2026-12-24T12:16Z FolderCache already compares the initial open facts with a fresh open, checks the borrowed file and closes both. I will pass those same facts to the existing reader callback. The optional store can read only after the safe open and receive decoded bytes only after the final check and close.
  - Kit readPixels supplies the checked bytes. The store owns their integrity, and Kit decodedImage checks geometry, length and the image budget. The existing readPicture path remains the default.

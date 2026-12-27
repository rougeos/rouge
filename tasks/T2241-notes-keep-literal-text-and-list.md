---
id: T2241
title: Notes — Keep literal text and list formatting when reopening an older note
status: queued
owner: apps-notes-text
area: apps
created: 2026-12-27
updated: 2026-12-27T23:05Z
parent: T496
---

## Goal

Compare the existing Notes title and body with the single document from Kit T791. A dash or a number can be part of the text. After someone makes a real list in the editor, it should still be a list on reopening.

Use a private copy of the local library. Keep the preview and the choice of storage format open.

## Done when

- [ ] Try the existing Notes library with the actual plainDocument and readDocument helpers, including literal markers, empty and multiline titles, backslashes, trailing lines and an edited list. Compare two reopens and a repeated conversion.
- [ ] Interrupt a write and try a competing edit with the same visible text but different formatting. Check the stored bytes after retry and identify what a conversion needs to preserve. Leave a repeatable comparison without changing the app or its schema.

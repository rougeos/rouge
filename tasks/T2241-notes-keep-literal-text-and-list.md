---
id: T2241
title: Notes — Keep literal text and list formatting when reopening an older note
status: done
owner: apps-notes-text
area: apps
created: 2026-12-27
updated: 2026-12-27T23:10Z
parent: T496
---

## Goal

Compare the existing Notes title and body with the single document from Kit T791. A dash or a number can be part of the text. After someone makes a real list in the editor, it should still be a list on reopening.

Use a private copy of the local library. Keep the preview and the choice of storage format open.

## Done when

- [x] Try the existing Notes library with the actual plainDocument and readDocument helpers, including literal markers, empty and multiline titles, backslashes, trailing lines and an edited list. Compare two reopens and a repeated conversion.
- [x] Interrupt a write and try a competing edit with the same visible text but different formatting. Check the stored bytes after retry and identify what a conversion needs to preserve. Leave a repeatable comparison without changing the app or its schema.

## Log

- 2026-12-27T23:05Z started: I will use the existing Notes SQLite library and Kit document helpers on generated titles, body text and edited lists. I will compare stored bytes across two fresh reads, a rollback and a formatting-only race.
- 2026-12-27T23:06Z Kit keeps list and task marks in the editor value. Reading only its title and text drops that formatting. A newline in an older title becomes a space.
  - I will compare raw bytes using known fixture origins and leave multiline titles alone. Notes already checks the original title and body on a retry.
- 2026-12-27T23:08Z The writer exited after three updates inside a transaction. All 18 original rows came back unchanged. Retrying converted 13 plain notes, left three multiline titles untouched and retained two existing editor values.
  - Both later processes read identical bytes and revisions. Rebuilding from the visible words changed five of the 15 editor values, including a final empty line.
- 2026-12-27T23:08Z checked: Try the existing Notes library with the actual plainDocument and readDocument helpers, including literal markers, empty and multiline titles, backslashes, trailing lines and an edited list. Compare two reopens and a repeated conversion.
- 2026-12-27T23:08Z Three real SQLite read-only errors retained the draft. The first retry saved one edited list. Checking a box changed no projected words, yet both competing retries changed zero rows and reported a conflict.
  - One peer used the normal Notes controller. A generated replacement also reused the revision, so only the check against the original stored content distinguished it.
- 2026-12-27T23:09Z Replayed all 13 original conditional writes after the retry and in each fresh process. All 39 matched zero rows. The schema stayed at version 2, and every stored title and body byte matched.
  - The comparison supplied the original format externally. Two notes with identical starting bytes meant a literal marker and a checked task. Conversion needs reliable origin information, raw editor content and a separate summary. The storage choice remains open.
- 2026-12-27T23:09Z checked: Interrupt a write and try a competing edit with the same visible text but different formatting. Check the stored bytes after retry and identify what a conversion needs to preserve. Leave a repeatable comparison without changing the app or its schema.
- 2026-12-27T23:09Z I inspected the conversion, retry conditions and summary query, then reproduced the recorded run. All 18 rows recovered after the interrupted conversion. Two new processes read back the expected bytes. The 39 stale writes changed no rows.
  - The test supplied the format separately. Rebuilding from the displayed text lost four lists or task states and one final blank line. Storing the editor value in the body also exposed markup in the existing summary. This was a trial with generated input.
- 2026-12-27T23:10Z done

## Result

The two fresh readers saw the expected bytes for all 18 notes. Both competing checkbox edits survived a retry. Rebuilding from visible words lost formatting or a blank line in five examples.
The trial supplied each format and kept three multiline titles unchanged. These findings landed in e40b2e52d. T496 still needs the format choice and the running editor.

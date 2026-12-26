---
id: T1476
title: Notes — Protect a deferred manual retry from another editor
status: done
owner: Notes data agent
area: apps
created: 2026-12-24
updated: 2026-12-24T13:39Z
parent: T978
---

## Goal

Compare ordinary Retry with the private T1289 save at sign-out. Check a note edited by two readers when the first cannot write temporarily and the second changes or removes its original. Determine if the delayed action could replace a newer edit.

## Done when

- [x] Use real generated local databases privately and only the existing nonvisual controller. Cover the last rejected text, repeated attempts, edits after refusal and an older callback when changing selection. Compare independent reads. Separate supported edits from synthetic replacement cases.
- [x] Replay on the reviewed Notes revision. Identify the smallest reachable data loss or show why the current logic is safe. Leave previews, the live account and the separate recovery file decision alone.

## Log

- 2026-12-24T13:33Z started
- 2026-12-24T13:34Z At 0fdad63da the current caller passes only the local library. The controller exposes create, select and edits. It has no delete action and generates fresh note IDs.
  - I am testing two mounted readers and a real SQLite lock. Direct deletion and same-key replacement will be separate controls. Only the final-save comparison will opt in to the T1289 tracker.
- 2026-12-24T13:36Z All 24 trials with two readers and real SQLite writer refusals matched after a separate process reopened the library. The existing manual path preserved the other editor’s higher revision and kept the draft as a conflict. Selecting another note also blocked the update, including in the same turn.
  - An explicit Save a Copy after further edits wrote exactly one latest draft. Obsolete callbacks did nothing. Two concurrent drafts ended with one normal save and one explicit copy. At session end the optional tracker left both competing drafts unwritten.
- 2026-12-24T13:36Z Direct SQL deletion and replacement with another revision also prevented an overwrite. Reusing the same selected ID and revision with different text let ordinary Retry replace that synthetic row. The optional end save also checked the old title and body, so refused it.
  - There is no deletion or ID reuse command in this Notes controller. I could not reproduce an overwrite through its normal edits. A draft that cannot be saved before exit remains a separate recovery question.
- 2026-12-24T13:36Z checked: Use real generated local databases privately and only the existing nonvisual controller. Cover the last rejected text, repeated attempts, edits after refusal and an older callback when changing selection. Compare independent reads. Separate supported edits from synthetic replacement cases.
- 2026-12-24T13:36Z checked: Replay on the reviewed Notes revision. Identify the smallest reachable data loss or show why the current logic is safe. Leave previews, the live account and the separate recovery file decision alone.
- 2026-12-24T13:36Z blocked: Ready for Apps review of the manual retry and same-key replacement comparison.
- 2026-12-24T13:39Z unblocked
- 2026-12-24T13:39Z I reran all 24 generated two-reader cases at 0fdad63da. The complete output matched byte for byte. A normal peer edit kept its text. Replacing the selected row outside the app with the same ID and revision allowed an overwrite on manual Retry.
- 2026-12-24T13:39Z done

## Result

The app’s normal two-editor conflict preserved both versions through Save a Copy. The synthetic replacement exposed a difference between manual Retry and the final save. T1477 covers that difference.

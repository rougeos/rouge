---
id: T1217
title: Table — Keep the previous selection anchor after a rejected change
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-24
updated: 2026-12-24T04:11Z
parent: T1215
---

## Goal

A controlled Table shows two rows, Work and Notes. Select Work. Make the next onSelectionChange throw synchronously when selecting Notes. Keep the supplied selection unchanged. After the error, Shift-click Work. The result includes Notes even though its selection failed.

Files T1215 reproduced this with a busy or full SQLite database. The visible selection and saved state stay on Work, but useSelectable.commit in selectable.ts has already moved the cursor and anchor. A later range can include the unintended folder in a file operation.

Keep asynchronous controlled updates working and preserve the error that prevents the subsequent Open in the same press. No Files workaround.

## Done when

- [ ] Show the incorrect range with two controlled rows and a synchronous rejection. After the change, the cursor, anchor and next Shift selection agree with the unmodified selection. Include the same-turn Open path.
- [ ] Check ordinary selection, pending controlled answers and a successful retry. Tell Apps when it can replay T1215 with the shared change.

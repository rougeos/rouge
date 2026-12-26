---
id: T1217
title: Table — Keep the previous selection anchor after a rejected change
status: done
owner: t1217-selection-refused
area: kit
created: 2026-12-24
updated: 2026-12-24T07:44Z
parent: T1215
---

## Goal

A controlled Table shows two rows, Work and Notes. Select Work. Make the next onSelectionChange throw synchronously when selecting Notes. Keep the supplied selection unchanged. After the error, Shift-click Work. The result includes Notes even though its selection failed.

Files T1215 reproduced this with a busy or full SQLite database. The visible selection and saved state stay on Work, but useSelectable.commit in selectable.ts has already moved the cursor and anchor. A later range can include the unintended folder in a file operation.

Keep asynchronous controlled updates working and preserve the error that prevents the subsequent Open in the same press. No Files workaround.

## Done when

- [x] Show the incorrect range with two controlled rows and a synchronous rejection. After the change, the cursor, anchor and next Shift selection agree with the unmodified selection. Include the same-turn Open path.
- [x] Check ordinary selection, pending controlled answers and a successful retry. Tell Apps when it can replay T1215 with the shared change.

## Log

- 2026-12-24T04:19Z assigned: t1217-selection-refused
- 2026-12-24T04:19Z started
- 2026-12-24T04:27Z Branch kit/t1217-selection-refused, commit 24700a81e, pushed.
  - Cause as the task says. Fix in useSelectable.commit: a controlled selection is recorded only after onSelectionChange returns, so a throw records nothing and the error goes on as before. A list's own selection is still recorded first and moves whatever the handler does.
  - Order chosen, with flushSync in mind: an app that renders inside its handler renders before the record; take() sees the keys as the app's own change, and the record applied after it restores the list's anchor and cursor (checked by a test). The other order (record, then undo on a throw) was tried: more code, and it restores from the last render's value.
  - One thing lost by the chosen order: an app that renders the new keys and then throws keeps the anchor but not the cursor.
  - node_modules: a folder of symbolic links in my worktree, from kc-c, with @rouge-kit pointing at my own packages.
  - Plain tests of components 183/183 (8 runs), tsc -p kit clean. Faults seen caught: old order (9 new tests fail), error swallowed (9), own selection waiting for the app (1), controlled never recorded (4).
  - Behavior parts given-selection, table-open, table-edit, lists: a hosted arm64 job is running.
- 2026-12-24T04:28Z Apps tested the mounted Files table with Kit at 02425fd8d and at 24700a81e. Six of 15 cases failed before the fix. All 15 passed after it. A refused change left the cursor and Shift selection on Work under both a busy and full database. The pending Save and transfers finished.
- 2026-12-24T04:29Z Read by the coordinator at 24700a81e and accepted; Apps' replay passes 15 of 15. Lands with the next tree once its hosted job is green.
- 2026-12-24T04:35Z Hosted arm64 job gh-51509187930 at 24700a81e: green. 175 PASS, 0 FAIL, 0 UNJUDGED (lists 115, table-edit 28, table-open 21, given-selection 11), with the built modules of kit run 51506102329. apps-coordinator's replay: 15/15. kit-coordinator accepted the head on condition of this job.
- 2026-12-24T04:42Z The hosted arm64 job 51509187930 is green: 175 checks passed, none failed or unjudged. Accepted for the next batch without a condition.
- 2026-12-24T07:44Z checked: Show the incorrect range with two controlled rows and a synchronous rejection. After the change, the cursor, anchor and next Shift selection agree with the unmodified selection. Include the same-turn Open path.
- 2026-12-24T07:44Z checked: Check ordinary selection, pending controlled answers and a successful retry. Tell Apps when it can replay T1215 with the shared change.
- 2026-12-24T07:44Z done

## Result

On main in 59049b4f7; 175 checks of lists and tables, and the apps side's own replay 15 of 15; kit run 51534947132 and desktop run 51534951840, read job by job.

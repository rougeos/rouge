---
id: T1932
title: Files — Keep both ends of a long name in the Name column
status: done
owner: Files table agent
area: apps
created: 2026-12-27
updated: 2026-12-27T05:42Z
parent: T866
---

## Goal

Apply the approved Similar Names example from T866 to the working browser. Keep both ends of long file names with the shared T861 table option. Leave the empty states with T951 and the sidebar fade with T1626.

The owner in T1626, 27 December 2026

“The file apps will need another case which is what happens when we want to truncate a large file name in the middle instead. I believe we already wrote some code for that.”

## Done when

- [x] Check three names with a common start in the minimum window. Each revision and extension can be seen. Selection, the full accessible label and the original file identity remain intact.
- [x] Review both appearances and the checks on both Linux targets, then land the Name column change on main.

## Log

- 2026-12-27T03:07Z started: Checking the approved T866 examples against the current FilesTable and Kit’s existing middle cut. Only the browser Name column is in scope.
- 2026-12-27T03:08Z The approved 455423e99 example uses TableColumn.cut on Name. Current FilesTable still passes a complete label and uses the original name as its key. Existing browser checks omit the cut setting.
  - Working from 531f71aca in kit/t1932-files-names, separately from the preview. Adding a check for the option, the complete text sent to Kit and exact selection keys.
- 2026-12-27T03:09Z The focused regression failed before the change. No column requested a middle cut. With the option on Name alone all eight Files table checks passed under the Apps lock.
  - Kit received the full labels for the three approved survey names and an escaped byte name. The selected row kept its complete key and Arrow Down reached the byte key. The rendered 680 × 360 view, native accessibility and Linux runs still need review.
- 2026-12-27T03:10Z Signed 669e9a6a1 on kit/t1932-files-names and handed it to the Apps coordinator for review. Only FilesTable and its existing test file changed. The worktree is clean.
  - The approved sample selects rev 02.pdf between rev 01.pdf and rev 02.docx. The original preview, sidebar, dialogs and empty states are unchanged. No push.
- 2026-12-27T03:10Z I verified the signature and repeated the eight table checks. Five views rendered before and after the change, in both appearances. The three names showed identical beginnings before. At 680 by 360 the new rows end in 01.pdf, 02.docx and 02.pdf, with the third selected.
  - The five accessibility trees matched apart from generated identifiers. Every name stayed complete. Both pictures of Browse Home, the wide listing and the short names were byte-identical to the originals. Kit has the commit for Linux checks.
- 2026-12-27T03:10Z checked: Check three names with a common start in the minimum window. Each revision and extension can be seen. Selection, the full accessible label and the original file identity remain intact.
- 2026-12-27T03:10Z blocked: Waiting for Kit to check 669e9a6a1 in the next combined build on both Linux targets and land the change.
- 2026-12-27T03:35Z Kit confirmed 669e9a6a1 in combined run 37 with T1920. The checks will run on hosted machines.
- 2026-12-27T05:42Z unblocked: Kit landed the Name column change in 1fd1c7954.
- 2026-12-27T05:42Z I compared the landed patch and the Files tree on main with build 37b (564202448, run 52060409537). The tree matched (0a1c45b04). I read both Linux unit logs. Each passed 728 of 729 Files tests with zero failures. Only the case for an absent icon helper was skipped.
  - Both logs include the Name column test for shortening the middle while keeping the full text and original selection keys. The light and dark comparisons are recorded above.
- 2026-12-27T05:42Z checked: Review both appearances and the checks on both Linux targets, then land the Name column change on main.
- 2026-12-27T05:42Z done

## Result

The browser List keeps both ends of a long name visible. The screen reader and file operations keep the whole name. Landed in 1fd1c7954.

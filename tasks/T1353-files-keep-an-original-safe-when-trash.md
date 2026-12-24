---
id: T1353
title: Files — Keep an original safe when Trash and a transfer overlap
status: done
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T09:20Z
parent: T1339
---

## Goal

A person can choose Copy To or Move To in one browser and send the same Home item to Trash in another. The two actions now share a cache, but were checked separately. Try that overlap before the actions are wired into the browser.

Use temporary generated files only. Keep the decision about moving across disks in T1297 and the interrupted folder choice in T1170.

## Done when

- [x] Exercise both browser controllers together on the reviewed tree. Hold the destination choice, queue admission and an in-progress operation in turn. Try restoring, replacing a name and closing a browser. Check the contents and identities of both items and any Undo.
- [x] Record where each command becomes independent of the browser, the actual calls, transfer results and final contents. Isolate any lost data or false success with a minimal replay. Leave user policy and visual changes out of the trial.

## Log

- 2026-12-24T09:12Z started
- 2026-12-24T09:14Z Traced the shared folder stamps, source proof at queue admission, and the separate item comparisons at submission. Preparing two mounted browsers with generated Home and Trash directories and a controlled Kit host on macOS.
- 2026-12-24T09:16Z First 16 mounted cases passed with generated files on macOS. Trash retired pending choices and admissions. Admitted jobs refused missing or replaced items, exact Undo allowed the original, and an open copy read original bytes. Checking the documented comparison-to-rename limit separately.
- 2026-12-24T09:18Z The 19-case replay isolated a false success in a controlled interleaving of the two native steps. Kit checks the source and then renames it in a separate call. If Move wins and a new item appears between those calls, Trash can take that replacement, leave the original identity on its record and offer Undo. Undo safely refused the mismatch. The reverse race marked the transfer destination changed. Without replacement the loser saw missing. No bytes were lost. This models the gap in Kit source, not a native Linux reproduction.
- 2026-12-24T09:18Z checked: Exercise both browser controllers together on the reviewed tree. Hold the destination choice, queue admission and an in-progress operation in turn. Try restoring, replacing a name and closing a browser. Check the contents and identities of both items and any Undo.
- 2026-12-24T09:18Z checked: Record where each command becomes independent of the browser, the actual calls, transfer results and final contents. Isolate any lost data or false success with a minimal replay. Leave user policy and visual changes out of the trial.
- 2026-12-24T09:19Z Replay, checksums and result traces are ready for Apps review under build/t1353. Files 00bc55df4 with Kit 175e31b88. The actual queue and JS wrappers ran over disposable generated files with a controlled native host. Closing the first browser canceled a pending choice but did not interrupt an admitted job. Closing the other after submission let Trash finish without giving its Undo to the first window.
- 2026-12-24T09:19Z blocked: Awaiting Apps review of the overlap trial and the separate native confirmation gap.
- 2026-12-24T09:19Z unblocked
- 2026-12-24T09:19Z I repeated all 19 cases. In the overlap that moved the replacement, the Trash record still named the original and Undo correctly refused. The earlier success message and offer of Undo were wrong. T1355 will verify the destination. The test controls the order of two steps and does not measure how often this happens on Linux.
- 2026-12-24T09:20Z done

## Result

Reproduced a false Trash confirmation in two browsers with a controlled host. The original and replacement survived. T1355 covers the confirmation. The comparison and native rename remain distinct operations.

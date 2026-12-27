---
id: T1424
title: Files — Follow the selected row when another window replaces the open folder
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:57Z
parent: T776
---

## Goal

A browser shows a selected item and another window moves that folder away. A folder with the same name can return before the next redraw. Check what the existing model shows and which item a pending action or Quick Look points to after the listing refreshes.

Keep the user’s other window and its navigation independent. A missing folder with no replacement and a normal edit of the same folder are useful comparisons.

## Done when

- [x] Use the current shared Files code and generated folders. Compare refresh before and after a replacement appears, including a child with the same name. Report saved and visible selection, details and outstanding work at each change.
- [x] Separate existing behavior from the proposed views. Give a minimal reproducible example of any action or detail still attached to an earlier item, or say what stayed correct. Do not choose a new selection policy or change the designs.

## Log

- 2026-12-24T11:50Z started
- 2026-12-24T11:51Z The current table resolves highlighted names against each listing. Restoring a saved window separately checks the folder and entry identities. Preparing a two-window comparison with held folder reads, including the exact Quick Look source and detail observers outside the production table.
- 2026-12-24T11:55Z Reproduced a stale directory Open in both the current FilesTable command and its row callback. A second window renames Project and the cache invalidates its listing. Before the new listing arrives, Open still accepts the displayed Pictures directory. It enters a different Project/Pictures, or commits a path with ENOTDIR or ENOENT. The ordinary and refreshed controls use the current directory.
  - The live highlight followed the same name despite a different parent and child. The stored proof stayed original and a fresh restore correctly withheld the highlight. The old Quick Look open was canceled, the delayed details did not publish, and the pending rename refused the changed parent.
- 2026-12-24T11:56Z Two bounded APFS replays matched across 47 readings. Both actual FilesTable callbacks committed history for stale entries. An unrelated in-place edit retained the original details, picture and pending chooser. A sibling rename kept the picture and retired the chooser. Results and replay are under build/t1424.
  - A synchronous check against the displayed listing at Open covers both routes. Following a same-name replacement after the fresh listing arrives is a separate question. No policy or source change.
- 2026-12-24T11:56Z checked: Use the current shared Files code and generated folders. Compare refresh before and after a replacement appears, including a child with the same name. Report saved and visible selection, details and outstanding work at each change.
- 2026-12-24T11:56Z checked: Separate existing behavior from the proposed views. Give a minimal reproducible example of any action or detail still attached to an earlier item, or say what stayed correct. Do not choose a new selection policy or change the designs.
- 2026-12-24T11:56Z blocked: Awaiting Apps review. T1427 tracks the stale folder Open correction.
- 2026-12-24T11:57Z done

## Result

Both Open paths used an invalidated folder in six of the ten browser cases. T1427 covers those six. A replacement can also inherit the live highlight despite a saved selection proof that correctly excludes it on restore. The independent window and unrelated in-place edit behaved as expected.

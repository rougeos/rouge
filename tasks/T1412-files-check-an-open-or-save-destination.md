---
id: T1412
title: Files — Check an Open or Save destination after its folder moves
status: done
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T11:17Z
parent: T659
---

## Goal

Review what an already open dialog does if another Files window renames its parent folder, moves it to Trash or puts a different folder in its place. Use generated documents, including a Save with a new name and an existing name.

Compare with the earlier checks for a single changed file. Keep the question about changes after handoff in T929 separate.

## Done when

- [x] Record what the existing controller actually submits before and after the folder changes. Compare Open, Save, Replace and a new-folder action with an unchanged control. Check the draft, selection and original disk contents.
- [x] Give a reproducible example of any incorrect submission or lost draft. Distinguish controlled responses from the live portal. No changes to delivery, the dialog design or the policy for granting access.

## Log

- 2026-12-24T11:09Z started
- 2026-12-24T11:11Z The earlier Save tests replaced individual items and reviewed new evidence after a refresh. Kit treats a missing or different folder as folderUnavailable, which follows a separate path. Comparing held replies with delivered refreshes using the mounted dialog controller, plus New Folder before and after its write.
- 2026-12-24T11:13Z Ordinary Open, Save and Replace withheld the old choice after a rename, Trash move or same-name parent substitution. Held folder replies showed folderUnavailable at the controlled Kit boundary, while a refreshed view required re-selection or review.
  - New Folder behaved differently. With the mkdir reply held after creation, another browser moved Project and a different Project/Album took its place. The chooser selected the unrelated Album in both the rename and Trash cases. Checking the next navigation and explicit Save.
- 2026-12-24T11:14Z The 54 generated Linux arm64 cases matched on a7bd93319 and 942ab1ebc. None of 32 stale Open or Save actions delivered a different destination. Explicit review or re-selection could proceed with fresh evidence and a new Replace when required.
  - New Folder selected a replacement Album in three cases. The same-name child alone was enough. The next confirmation entered the unrelated Album and a further deliberate Save submitted its path. No automatic submission occurred.
  - Run bash build/t1412/replay. The test uses a real mkdir, generated documents, recording Kit input and controlled pin answers. No live portal or write to a document.
- 2026-12-24T11:14Z checked: Record what the existing controller actually submits before and after the folder changes. Compare Open, Save, Replace and a new-folder action with an unchanged control. Check the draft, selection and original disk contents.
- 2026-12-24T11:14Z checked: Give a reproducible example of any incorrect submission or lost draft. Distinguish controlled responses from the live portal. No changes to delivery, the dialog design or the policy for granting access.
- 2026-12-24T11:17Z I compared the 54 records on a7bd93319 with 942ab1ebc and read the three submissions that named replacementAlbum. Each required navigation followed by an explicit Save. The underlying new folder had already been created.
- 2026-12-24T11:17Z done

## Result

The controlled Save dialog could select a different folder with the same name after New Folder. It happened after moving the parent, moving it to Trash or replacing only the child. Ordinary Open, Save and Replace withheld the stale choice.

T1414 covers the correction. The 54 cases used real temporary folders and a controlled recipient, without a live portal.

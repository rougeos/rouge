---
id: T2759
title: Files — Name a new folder in place
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-30
updated: 2026-12-31T07:05Z
blocked: When you create a folder in Files, does naming it directly beneath its icon or in its row work well in all three views? Try Return to keep the folder and Escape to discard it.
waiting: the owner
parent: T634
preview: canvas kit/t2759-inline-folder: Apps/Files/New Folder — List; Apps/Files/New Folder — Large Icons; Apps/Files/New Folder — Columns
---

## Goal

Try New Folder in the current view, with the name editable where that folder appears. Check what happens on Return, Escape and a name conflict before changing how Files creates anything on disk.

## Thread

- 2026-12-30T07:36Z agent, iteration 1: Does naming the new folder in place feel right in all three views?
  - Type over “untitled folder” and press Return, or press Escape to discard it. Try “Projects” in List to see what happens with a name already in use. These are sample folders.

## Done when

- [ ] Review the name field, selection, cancellation and conflicts in all three folder views.
- [ ] Verify the installed command, including sorting, focus and a name already in use. Preserve the checks on the created folder in T1187.

## Log

- 2026-12-30T07:25Z Mac reported a request to create folders inline on the Air. The existing Rename control works in all three views. Keep creation and cancellation in this review separate from Open and Save.
- 2026-12-30T07:32Z started
- 2026-12-30T07:33Z The current New Folder command opens a dialog. Try Kit’s existing inline edit controls in the real folder views over sample data, with a suggested name, Return to accept and Escape to discard the draft.
- 2026-12-30T07:36Z preview: canvas kit/t2759-inline-folder: Apps/Files/New Folder — List; Apps/Files/New Folder — Large Icons; Apps/Files/New Folder — Columns
- 2026-12-30T07:36Z Preview f5e81da61a starts with the proposed folder first and its suggested name selected. The sample sorts the new item when accepted. Escape drops the draft. No disk changes.
  - Types passed. I checked the selected name field in all three views, including a nested column. Each rendered at 1× and 2× in both appearances. Keyboard and conflict behavior still need interactive review.
- 2026-12-30T07:36Z blocked: Waiting for the owner’s review of the inline name field in List, Large Icons and Columns. No change to the installed command yet.
- 2026-12-31T07:05Z blocked: When you create a folder in Files, does naming it directly beneath its icon or in its row work well in all three views? Try Return to keep the folder and Escape to discard it.

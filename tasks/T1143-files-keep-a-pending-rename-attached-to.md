---
id: T1143
title: Files — Keep a pending rename attached to the chosen item
status: in-progress
owner: Files session agent
area: apps
created: 2026-12-24
updated: 2026-12-24T01:10Z
parent: T634
---

## Goal

An edit can wait while another window changes the folder. Determine what the existing local writer will do if the earlier item is gone and a new file now has its name.

Review the gap between choosing the item and submitting the request. T715 already covers changes after submission. Keep the design round separate and use only generated folders.

## Done when

- [ ] Trace what the current selection key, folder identity and writer guarantee across a delayed request. Cover a replacement at the same name, a new destination and a move away and back.
- [ ] Show how to reject a stale choice without overwriting or silently renaming another item. Identify what belongs in Files and what needs a shared primitive. State the remaining limits.

## Log

- 2026-12-24T01:09Z started: Review the existing writer and window selection before connecting the rename dialog.
- 2026-12-24T01:10Z Reading T635 and T715 against current Files and Kit. Separating the owner of the original source name from the existing no-replace rule for the destination. No design or product changes.

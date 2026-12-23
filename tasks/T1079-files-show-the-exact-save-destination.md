---
id: T1079
title: Files — Show the exact Save destination while comparing pictures
status: in-progress
owner: Files dialogs agent
area: apps
created: 2026-12-23
updated: 2026-12-23T22:14Z
parent: T659
---

## Goal

T1075 found that a literal escape and a byte name can look identical before a parent folder has been listed. Show the person where Save will put the document even while Quick Look shows a different picture.

Prepare a design comparison for T659. Keep the existing Attach and Save examples usable and separate the editable name from the full destination. Use sample files only.

## Done when

- [ ] Try the current Downloads example and longer paths with repeated folder names. Distinguish an escaped byte from a literal name. Preserve ordinary names and joining characters. Review long and bidirectional examples.
- [ ] Keep the filename, destination and buttons legible with and without Quick Look. Check the focused examples offscreen and check types. Keep the current preview available until coordinator review.
- [ ] Share pictures and a proposed iteration through T659 for owner review. Leave live file access and verification for the approved design.

## Log

- 2026-12-23T22:13Z started
- 2026-12-23T22:14Z The current T659 entries start in Downloads. The matching offscreen runtime passed its source stamp check against 919d00373. Keeping the registered preview untouched and preparing additional samples in a separate worktree.

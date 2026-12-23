---
id: T658
title: Files — Follow the account’s standard folders and translate their labels
status: in-progress
owner: Preview window agent
area: apps
created: 2026-12-23
updated: 2026-12-23T06:53Z
parent: T493
---

## Goal

D407 names Documents, Downloads and Projects on disk for new accounts. The desktop shows localized labels. Desktop is no longer one of the standard folders.

Coordinate with Kit and OS on reading user-dirs.dirs and identifying the corresponding folders. Show ordinary user-created folders as usual. Existing accounts must remain intact.

Start with the path and display model. Keep the active Quick Look and Files action previews independent of this branch.

## Done when

- [ ] Resolve Documents and Downloads from the account configuration. Recognize Projects in Home. Never create, rename or hide folders in an existing account.
- [ ] Review localized labels and favorites with the owner. Keep the exact identity for opening and renaming. A Home fallback must not duplicate Home in the sidebar.
- [ ] Check new and pre-existing accounts, redirected folders, missing folders, translation collisions and a change of language. Verify no additional work delays folder opening.

## Log

- 2026-12-23T06:52Z started: Checking how Kit supplies account folders and how Files keeps exact names separate from display labels.
- 2026-12-23T06:53Z Files currently checks for Desktop, Documents and Downloads by literal name in Home. Kit has no reader for the account folder settings on main.
  - The design will keep the exact path for actions and selection, and translate only display labels. Requested account paths from Kit through the Apps coordinator.
- 2026-12-23T06:53Z Kit T660 requests configured Documents and Downloads. OS T493 is checking older accounts. Prepare the sample with injected locations. Project folders still use the exact names on disk.

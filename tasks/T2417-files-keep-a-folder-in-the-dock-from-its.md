---
id: T2417
title: Files — Keep a folder in the dock from its context menu
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T15:18Z
blocked: Waiting for Kit to support reading and changing a folder’s place in the dock under T774 and T780. The first dock folder alone does not provide this call.
parent: T774
---

## Goal

Let someone keep a folder in the dock while browsing in Files (D270, T774, T780). Right-clicking a folder or its shortcut in the sidebar should offer the same action.

Try a checked “Keep in Dock” item for a single local folder in Home. Files would ask Kit to add or remove that folder and read the current state from the dock. Keep unavailable actions out of the menu.

Keep this independent of the choices for Downloads in the dock and of the Favorites menu review in T1690. Leave network shares and removable disks for later.

## Done when

- [ ] Agree with Kit on how Files identifies a folder and learns whether it is in the dock. Check a missing helper and a change made from the dock.
- [ ] Try the menu on a folder and its sidebar shortcut. Verify that the action affects the folder under the pointer even when another row is selected. Leave Favorites and the folder itself unchanged.
- [ ] Check both architectures and the installed desktop. Pin two folders with the same display name, remove one from the dock and verify what remains after sign-in.

## Log

- 2026-12-28T15:18Z blocked: Waiting for Kit to support reading and changing a folder’s place in the dock under T774 and T780. The first dock folder alone does not provide this call.

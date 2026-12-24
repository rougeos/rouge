---
id: T1200
title: Files — Move to Trash through the private view of the Home volume
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-24
updated: 2026-12-24T03:21Z
parent: T723
---

## Goal

OS T783 places Trash beside the files in Home. Both directions of a reversible move must use the second view of the person’s volume. The earlier T819 trial instead treated a name under Home as reserved.

Check what remains on disk across the account migration. Adapt the existing Files operations for the new layout without exposing any new action in the browser. Keep app removal and portal requests separate.

## Done when

- [x] Trace saved identities across the app sources and report any migration needs to OS. Keep the layout and D516 consequences in sync with T783.
- [ ] Move and restore through one mount. Refuse an absent or mismatched volume without creating a substitute. Keep every ordinary Home name usable. Exercise conflict, replacement, cache refresh, byte names and a fresh Put Back using generated folders.
- [ ] Review the change, its types and both Linux results before landing. Distinguish the fixture from the installed account checks in T783.

## Log

- 2026-12-24T03:17Z started
- 2026-12-24T03:17Z T819 assumes one reserved folder under Home and uses that name to refresh the cache. T783 instead mounts the volume separately, with files and trash as siblings. A session either has trash/info from the start or lacks Trash.
  - OS confirmed the later account migration starts with an empty Trash and leaves existing records alone. Files writes the original parent and item to .trashinfo through Kit. A different parent must stop automatic Put Back.
  - T785 also stores the parent and selected items in open_windows.selection_proof. Changing the full parent token clears the highlight under D517. The window and path still restore. Reported both uses to OS and Kit.
- 2026-12-24T03:18Z checked: Trace saved identities across the app sources and report any migration needs to OS. Keep the layout and D516 consequences in sync with T783.
- 2026-12-24T03:18Z Updated the implementation consequences in D516 and the Files spec without changing the owner’s choice. The earlier T724 comparison remains identified as a trial.
  - The OS image check will use a generated account. For the Files check, bind the files directory separately as Home, then compare the two views before a move.
- 2026-12-24T03:21Z The T819 operation currently pins Home and invalidates a guessed Trash path within that cache. Kit reports otherVolume when given two different mounts. I will acquire the OS volume without creating anything, compare it to the Home view, pass both handles through the private mount and refresh only Home and moved descendants.

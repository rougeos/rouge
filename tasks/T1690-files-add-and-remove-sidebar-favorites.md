---
id: T1690
title: Files — Add and remove sidebar favorites
status: in-progress
owner: Files actions agent
area: apps
created: 2026-12-26
updated: 2026-12-27T20:42Z
blocked: Waiting for Kit T2060 to expose the row menu and reordering. The star design has been withdrawn.
parent: T658
---

## Goal

Let someone remove the Downloads favorite and add another folder to Favorites. Changing a favorite leaves the folder and the download location in each app alone.

Review how to add a folder, remove a shortcut and bring it back. Account for a folder that becomes temporarily unavailable.

## Thread

- 2026-12-26T14:43Z agent, iteration 1: Edit Favorites opens with Downloads selected. Remove it with the star, open Projects, select Atlas and add it. You can bring Downloads back from Home. Only the shortcuts change.
  - Unavailable Favorite shows how to keep or remove a missing folder. The two Maps shortcuts show their parent folders.
  - Does the star make it clear which folder you’re changing?
- 2026-12-27T12:52Z owner: - We won't do this with a button, but instead with a context menu. Both to add and remove.
  - We will need re-ordering support. Let's make sure we build dnd support at the kit level.
- 2026-12-27T12:53Z agent, state: I’ll remove the star and use context menus for both actions. I’ll check Kit’s drag and drop support for reordering the sidebar.

## Done when

- [ ] Review the actions in Files with the owner. Show how a person can replace Downloads, bring the original shortcut back and distinguish two folders with the same name.
- [ ] After approval, verify keyboard and pointer use, reopening the app, unavailable destinations and a changed account configuration. No duplicate shortcuts or changes to the folders themselves.

## Log

- 2026-12-26T14:38Z started: Checking the public sidebar and toolbar actions for adding, removing and restoring favorites. The design will use generated folders with no saved changes.
- 2026-12-26T14:41Z Prepared Edit Favorites and Unavailable Favorite in an isolated canvas. Both use the real Files browser with generated destinations and a temporary list of shortcuts. The first strict Files type check passed. Both examples drew at 980 and 680 points in light and dark.
- 2026-12-26T14:42Z The first drawings showed a fixed list beside the editable toolbar. Both now use the same temporary favorites. Home has no remove action. The selected sidebar shortcut has a minus button, and the labeled star acts on a folder in the table or on the open folder.
  - Inspected ordinary and narrow drawings in light and dark, plus separate Add and Maps presets. The missing Vault remains visible with its status and can be removed. The two Maps shortcuts show their parents.
  - Signed design 99c7bd49e locally from f3704139a and sent it for review. No changes to stored data, the registered preview or website. Keyboard, pointer, reopening and account changes await approval.
- 2026-12-26T14:43Z Reviewed the signed draft 99c7bd49e in both appearances. The star label fits the 680 point window. Removing a shortcut leaves the folder visible in Home. The two Maps labels include different parent names.
  - The examples use temporary state. Repeated parent names and very long labels still need attention before release.
- 2026-12-26T14:43Z preview: canvas kit/t1690-favorites: Apps/Files/Favorites/Edit Favorites; Apps/Files/Favorites/Unavailable Favorite
- 2026-12-26T14:43Z blocked: Waiting for the owner to review the star and sidebar actions in the two Favorites examples.
- 2026-12-27T06:08Z T1972 showed two distinct shortcuts both called Dokumente in German and 문서 in Korean even at 200 points. The current sample compares final path components before translation. Compare the labels people see, then add enough of the parent path to distinguish the destinations. Keep the exact paths for actions.
  - Kit T1974 covers the separate problem where the badge and minus displace the name of an unavailable folder. The two registered previews and this review question are unchanged.
- 2026-12-27T06:23Z T1975’s private draft adds only enough parents to separate matching labels in the current language. The distinguishing part of Projekte/Dokumente remains visible at 160 points, and A/Trips/Maps fits beside B/Trips/Maps and a literal Maps (Trips).
  - Keep the exact keys. Names written with equivalent Unicode forms can still look alike when no more parents are available. The review previews remain unchanged.
- 2026-12-27T12:53Z The owner, 27 December 2026
  - “We won't do this with a button, but instead with a context menu. Both to add and remove.”
  - “We will need re-ordering support. Let's make sure we build dnd support at the kit level.”
- 2026-12-27T12:53Z unblocked: The owner has chosen context menus and asked for reordering.
- 2026-12-27T12:55Z Kit T2060 covers row menus and dragging shortcuts inside Favorites. The current Sidebar offers trailing actions but no row menu or reorder callback. T1627 covers another case, dragging out of the window.
  - Remove the star from the design. Adding or removing a favorite via the context menu must act on the target even when another row is selected.
- 2026-12-27T12:55Z preview cleared
- 2026-12-27T12:55Z blocked: Waiting for Kit T2060 to expose the row menu and reordering. The star design has been withdrawn.
- 2026-12-27T20:41Z Kit is working on T2060 in two parts. A context menu for a single target comes first. Drag reordering follows its own design review.
  - Confirmed Home stays fixed and unavailable shortcuts remain removable. Asked about the end of the section, changed targets and keyboard use. The Table menu can already take Add to Favorites.
- 2026-12-27T20:42Z T2193 stages Add to Favorites on a folder in List. Kit will send the sidebar menu interface and work branch for T2060. Keep the star preview withdrawn.
- 2026-12-27T20:42Z Kit proposes ContextMenu around Sidebar with the pressed item key, and isOpenable set to false for an unavailable shortcut. The row keeps keyboard focus and its menu without opening a folder.
  - Use the existing unavailable label. Wait for kit/t2060-row-menu before integrating this part.

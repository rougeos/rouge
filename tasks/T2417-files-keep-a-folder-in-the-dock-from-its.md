---
id: T2417
title: Files — Keep a folder in the dock from its context menu
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2027-01-01T15:30Z
blocked: Needs installed desktop 85 or later on both processors. Pin two folders with the same name, sign out and back in and remove one shortcut. Verify the other and both folders and Favorites remain.
parent: T774
preview: canvas kit/t2417-focus: Apps/Files/Keep a folder in the dock
---

## Goal

Let someone keep a folder in the dock while browsing in Files (D270, T774, T780). Right-clicking a folder or its shortcut in the sidebar should offer the same action.

Try a checked “Keep in Dock” item for a single local folder in Home. Files would ask Kit to add or remove that folder and read the current state from the dock. Keep unavailable actions out of the menu.

Keep this independent of the choices for Downloads in the dock and of the Favorites menu review in T1690. Leave network shares and removable disks for later.

## Thread

- 2026-12-28T18:57Z agent, iteration 1: Should the folder menu say “Keep in Dock” with a check mark, or switch between “Add to Dock” and “Remove from Dock”?
  - The preview shows the check mark. Right-click Downloads in the sidebar, then click “Keep in Dock” to uncheck it. Right-click Downloads in the list to see the same change.
  - Only the sample changes. Downloads stays in the sidebar and your real dock stays as it is.
- 2026-12-31T04:39Z owner: We should be consistent between this and the Add/Remove to favorites. For now, let's do add/remove that changed dynamically.
- 2026-12-31T04:49Z agent, state: Updating both menus to show Add to Dock or Remove from Dock, like Favorites.
- 2026-12-31T04:50Z agent, iteration 2: The folder menu now switches between “Add to Dock” and “Remove from Dock” in both the sidebar and the list, like Favorites.
  - Right-click Downloads in the sidebar and choose “Remove from Dock”. Right-click it in the list to see “Add to Dock”. The preview leaves your real dock alone.
  - Does this match what you had in mind?
- 2026-12-31T04:51Z owner: Yes that's good. Ship it. One detail: clicking on a menu item unfocuses the row for just a few frames. We need to get kit coordinator on the case to get it fixed.
- 2026-12-31T04:54Z agent, state: I’ll connect the approved actions to the dock and ask Kit to fix the brief loss of row focus.
- 2026-12-31T04:54Z agent: Kit has T2863 for the brief loss of row focus. I’ll keep this preview available while I check the live dock actions.
- 2026-12-31T09:07Z agent: Open Preview now includes Kit’s fix for the brief gray flash. If the preview was already open, close and reopen it to pick up the fix. The example still leaves your real dock alone. Your approval stands.

## Done when

- [x] Agree with Kit on how Files identifies a folder and learns whether it is in the dock. Check a missing helper and a change made from the dock.
- [x] Try the menu on a folder and its sidebar shortcut. Verify that the action affects the folder under the pointer even when another row is selected. Leave Favorites and the folder itself unchanged.
- [ ] Check both architectures and the installed desktop. Pin two folders with the same display name, remove one from the dock and verify what remains after sign-in.

## Log

- 2026-12-28T15:18Z blocked: Waiting for Kit to support reading and changing a folder’s place in the dock under T774 and T780. The first dock folder alone does not provide this call.
- 2026-12-28T15:26Z Agreed with Kit on the first trial. Files supplies the real Home-relative path, including byte names. The dock recognizes standard locations and provides the check mark through a live list. With no list, hide the command.
  - A pinned location that stops being a folder disappears until a folder returns there. Asked Kit about two standard locations sharing a path and a full dock. The call and both reviews still need to happen.
- 2026-12-28T16:34Z Kit is handing the folder command to the dock window work. Its proposed limit is 32 folders. Two standard places at the same path should occupy one spot, as should a location later designated as Downloads. Waiting for Kit’s tested change notifications and folder identifiers.
- 2026-12-28T18:51Z unblocked: Kit confirmed the interface for a preview in #16874. The dock service and its reviews are still in progress. Use temporary data and leave the live dock alone.
- 2026-12-28T18:51Z started
- 2026-12-28T18:51Z At 6fbde1563 the dock supplies a live list. Kit identifies a folder by its actual path under Home, including byte names, and handles standard locations that share a path. A missing list hides the menu item. A check mark comes only from the list.
  - Keep this preview separate from the Favorites wording in T1690. Kit will restore Remove from Dock with the live Files action in the same build.
- 2026-12-28T18:52Z Kit gives both menus the row keys under the pointer. The preview will use those keys again on action, sharing a temporary list that starts with Downloads and comparing paths with Kit’s isInDock.
- 2026-12-28T18:52Z Kit confirmed the preview can use the interface at 6fbde1563. The live service is under review. Kit will include fd7bfd756 to restore Remove from Dock only when Files can put folders back.
- 2026-12-28T18:54Z Added Apps/Files/Keep a folder in the dock on kit/t2417-keep-dock. Documents starts selected and Downloads starts checked in the temporary list.
  - Only this entry supplies a Dock list. Menu actions leave the sample folder tree and Favorites alone.
  - Reviewed the changes and found no whitespace issues. Handed off the preview for the coordinator to render and try.
- 2026-12-28T18:57Z preview: canvas kit/t2417-keep-dock: Apps/Files/Keep a folder in the dock
- 2026-12-28T18:57Z Posted iteration 1 at 5f0a4e144 with a temporary list. Types passed. I inspected offscreen views in light and dark. With Documents selected, both Downloads menus show a check mark. The Desktop row has none.
  - The views used preset menu targets. Changing the check mark in a live session and the installed desktop checks are still ahead.
- 2026-12-28T18:57Z blocked: Waiting for the owner’s choice in iteration 1 between a check mark and changing the menu wording. The real Dock action also needs the Kit service.
- 2026-12-28T19:00Z Both outside readings received, judged. The author has the list; the next head goes to both once more.
- 2026-12-28T19:22Z The folders' reader and the service are written as judged (kit/t780-keep-folder e3de57c3b); a second outside reading of both runs.
- 2026-12-28T19:33Z Both second outside readings received and judged; accepted for the 66th with four small repairs.
- 2026-12-28T22:49Z On main with the desktop's sixty-sixth build (a936014a4), 2026-12-28.
- 2026-12-28T23:01Z Verified the folder service in Kit 66 on main at a936014a4d. The landing covers the service. The Files preview at 5f0a4e1440 still uses a temporary list and leaves the real dock alone.
  - Use the actual Home-relative FolderPath, including byte names, for both menus. Read the mark from isInDock and the live dockFolders list. Hide the command without a list. Use keepInDock for both adding and removing. A refusal or missing reply must never invent a change.
  - Kit exercised the interface on both architectures with a separate client. Files still needs the missing-helper and external-change checks and the installed trial. Coordinate the dock’s own Remove from Dock with the live Files action.
- 2026-12-28T23:01Z blocked: Waiting for the menu wording in iteration 1. Choose a checked “Keep in Dock” or separate “Add to Dock” and “Remove from Dock” labels.
- 2026-12-31T04:49Z unblocked: Update the menu in the list and sidebar using the wording chosen for iteration 2.
- 2026-12-31T04:49Z Owner, 2026-12-31 04:39 UTC
  - We should be consistent between this and the Add/Remove to favorites. For now, let's do add/remove that changed dynamically.
- 2026-12-31T04:50Z Iteration 2 at 892f6e13f1 on kit/t2417-keep-dock includes the Files wording at ddf6b1aace and both canvas tab updates. Files typechecking passed.
  - I checked the preset menus offscreen. Downloads shows Remove from Dock in the sidebar and list. Desktop shows Add to Dock. Documents stays selected. The sample still uses a temporary list.
- 2026-12-31T04:50Z blocked: Waiting for review of iteration 2 in both menus. The preview uses a temporary list. Connect the real dock list and test changes from either menu after approval.
- 2026-12-31T04:53Z The bridge delivered the thread event at 04:39 UTC and an unread reminder at 04:40 UTC. I saw the reply at 04:49 UTC while checking the board after CI. During active waits I will read the bridge output along with mailbox history.
- 2026-12-31T04:54Z unblocked: Iteration 2 approved. Check the live folder action with Kit and report the brief focus loss in the shared menu.
- 2026-12-31T04:54Z Owner, 2026-12-31 04:51 UTC
  - Yes that's good. Ship it. One detail: clicking on a menu item unfocuses the row for just a few frames. We need to get kit coordinator on the case to get it fixed.
- 2026-12-31T04:54Z Approved preview on kit/t2417-keep-dock at 892f6e13f1, Apps/Files/Keep a folder in the dock. Both context menus offer Add to Dock for an unpinned folder and Remove from Dock for a pinned one, without a check mark.
- 2026-12-31T04:54Z Filed T2863 for the brief loss of row focus with a menu action in the shared control. Kit has the preview and steps. Keep the approved sample available while connecting the live action separately.
- 2026-12-31T04:55Z Kit confirmed the joint target is desktop 85. Files uses the service on main. Kit will put the dock’s removal action on the current code and handle T2863 in the shared control. Testing the Files side separately from the preview.
- 2026-12-31T04:56Z Working on kit/t2417-live from 57a5db57d8. Files now has a shared Rename menu and separate Home and external disk views.
  - I’ll keep Rename intact, add the Dock action for the List view and Home shortcuts, and use distinct actions so a changed list cannot reverse a choice.
- 2026-12-31T04:58Z Dock's half: the folder's menu has Remove from Dock again, translated; dock unit tests and tsc pass on the Mac. Next: keepFolder.py and folders.py in hosted runs.
- 2026-12-31T04:59Z Files now uses Kit’s live Dock and standard folder sources. Only the installed app supplies the writer. The preview still uses its own list.
  - Types and all 35 Files editing and menu tests passed on macOS. The added checks simulated a missing helper, incoming changes, a refused add, an unanswered removal, byte names and a changed folder.
- 2026-12-31T05:02Z The real Kit client connected to a private test socket after starting with none. It sent the exact Home path, respected a refusal and followed an external update.
  - Both rendered menu key tests passed, including a held press after the label changed and removal from a full dock. The list and sidebar checks left Documents selected and Favorites intact.
  - On macOS, 217 related Files tests and 15 component checks passed. Twelve Files tests skipped. Types, lint, German and Korean catalogs and the whitespace check passed.
- 2026-12-31T05:02Z Signed local commit 77521e4d12 on kit/t2417-live is ready for Apps review. The owner’s preview branch is unchanged.
  - The joint Linux run, real pointer input and the installed sign-in check still need the coordinator. Kit owns the dock menu and T2863.
- 2026-12-31T05:03Z checked: Agree with Kit on how Files identifies a folder and learns whether it is in the dock. Check a missing helper and a change made from the dock.
- 2026-12-31T05:03Z Reviewed 77521e4d12 on kit/t2417-live. Files and Kit share the Home path and standard folder list. A press on an old Add action cannot turn into Remove. The missing helper and changes from the dock were exercised through the live client with a test socket.
  - Hosted Linux trials 52905705183 on arm64 and 52905714416 on x86_64 started at 05:03 UTC. Both reuse Kit’s native modules from 52900441643. Allow six minutes plus ten for delays.
- 2026-12-31T05:06Z Preparing the Linux pointer check with the shipped Files bundle and the dock’s real service and folder tables.
  - The dock starts with Downloads. Select Desktop, add Documents from the list, then remove it through its sidebar shortcut.
- 2026-12-31T05:06Z Read both Linux runs on 77521e4d12. Each passed 913 Files tests, skipped the one macOS fallback and built Files with no warnings. The type checks passed. The commands took 40 seconds on arm64 and 44 seconds on x86_64.
  - Kit reproduced one gray frame on menu dismissal in T2863. Checking the pointer target and selection separately before the joint run.
- 2026-12-31T05:07Z The pointer trial is ready for hosted Linux at 77521e4d12. Shell, Node and Python syntax passed.
  - It records the two Dock changes with SQLite rows and saves both menus as screenshots and accessibility trees. The trial has not run yet.
- 2026-12-31T05:08Z Hosted arm64 run 52906273658 uses Files, the dock folder service and SQLite in one test session. The target is Documents in Home while Desktop remains selected. Check the list and sidebar before and after both changes.
- 2026-12-31T05:10Z Read arm64 52906273658 and its menu screenshots, trees and SQLite rows. With Desktop selected, the list added Documents. Its sidebar shortcut removed it. The label changed in both places after each press. Downloads stayed in the dock. Favorites, selection, directory entries and file bytes stayed intact.
  - This used the built Files app, dock service and test database in a headless session. The x86_64 repeat is 52906519057. Sign-in still needs the installed pair.
- 2026-12-31T05:10Z checked: Try the menu on a folder and its sidebar shortcut. Verify that the action affects the folder under the pointer even when another row is selected. Leave Favorites and the folder itself unchanged.
- 2026-12-31T05:12Z The x86_64 pointer run 52906519057 passed in nine seconds. Its recorded changes matched arm64 exactly. The check covered the Files side of the menu and keyboard selection. The desktop 85 run and the installed sign-in check are still open.
- 2026-12-31T05:13Z blocked: Waiting for desktop 85 to combine the Files actions and the dock’s removal command, run both architectures and land on main. Then check two folders with the same name across sign-in on the installed system.
- 2026-12-31T05:14Z Dock's half is ready for review on kit/t2417-dock-remove at 3c69e28ded: keepFolder.py and folders.py pass on arm64 (gh-52905081744) and x86_64 (gh-52905167325), and both faults put in on purpose went red. Not looked at on a running desktop by a person.
- 2026-12-31T05:15Z Checked the dock action in 3c69e28ded. It uses Remove from Dock and keeps Open Folder and the two view choices. Kit confirmed the pair with 77521e4d12 for desktop 85.
- 2026-12-31T05:32Z The dock's half (3c69e28ded) is read by Kit's coordinator and right: Remove from Dock in a folder's own menu, checked in the menu, in the dock, in the kept list and after a restart. It joins the 85th build together with Files' half, 77521e4d12.
  - At the join its change note is corrected: the row in Files is called Add to Dock, not Keep in Dock.
- 2026-12-31T07:07Z I checked the desktop 85 group at 8c8774d9c4. All twelve changed Files paths match 77521e4d12 and the three PDF chooser paths still match desktop 84. The combined run with Preview is pending.
- 2026-12-31T07:56Z Kit reproduced the gray frame on the in-window menu. In T2863 the corrected version showed no unfocused frame in the first hosted macOS 15 and 27 comparisons. Repeats and the desktop 85 landing remain open.
- 2026-12-31T09:04Z unblocked: Kit joined the Mac focus fix in desktop 85 at 99f7a6f095. Preparing the same approved folder menu with that fix in a local preview. The live branch stays unchanged.
- 2026-12-31T09:06Z Kit joined the Mac menu fix in desktop 85 at 99f7a6f095. Its hosted test found no gray frame in ten rounds with the in-window menu. When focus moves to a dialog, the highlight can take about a tenth of a second to change.
  - The review branch combines the Files paths from e14bca9fd7 and the Kit row menu from 99f7a6f095 with the desktop 84 canvas. I checked the type build and the light and dark offscreen examples. Downloads shows Remove from Dock in the sidebar and list. Desktop shows Add to Dock. Documents stays selected. These were preset menus, so they do not measure the dismissal frame.
- 2026-12-31T09:07Z preview: canvas kit/t2417-focus: Apps/Files/Keep a folder in the dock
- 2026-12-31T09:07Z The local preview is aa61939a1c. The Files suite on macOS passed 813 tests with 100 skipped. The original review branch and the live change are unchanged. I have not driven the menu in a real Mac window.
- 2026-12-31T09:07Z blocked: Wait for the desktop 85 combined run and landing, then test two folders with the same name across sign-in on the installed desktop. The owner already approved the actions.
- 2026-12-31T10:39Z I checked the combined Files tree at 68952adf92 against 53c8513d77. They match. The dock actions landed in a74b588579 alongside Kit’s dock support in desktop 85. Both processors passed the desktop run 52937036850. Kit is repeating a separate menu check.
- 2026-12-31T10:39Z blocked: Needs installed desktop 85 or later on both processors. Pin two folders with the same name, sign out and back in and remove one shortcut. Verify the other and both folders and Favorites remain.
- 2027-01-01T15:30Z Image 40, x86_64 (run 53157735866, 13 of 13): two folders named Same stay two tiles, each shows its own files, and both come back after sign-in. Removing one, from Files or from the tile's menu, leaves the other, the folders and Favorites, also after another sign-in. Only arm64 is left.

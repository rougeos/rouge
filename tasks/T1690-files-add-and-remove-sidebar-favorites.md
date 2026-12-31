---
id: T1690
title: Files — Add and remove sidebar favorites
status: in-progress
owner: apps-coordinator
area: apps
created: 2026-12-26
updated: 2026-12-31T15:30Z
blocked: Should the Files menu say “Add to Favorites” or “Add Desktop to Favorites”? Leave Documents selected and right-click Desktop. Which wording makes clear which folder will be added?
waiting: the owner
parent: T658
preview: canvas kit/t1690-away: Apps/Files/Favorites/Add and remove favorites; Apps/Files/Favorites/An unavailable favorite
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
- 2026-12-27T20:54Z agent, iteration 2: Right-click Downloads in the sidebar and choose Remove from Favorites. Then right-click Downloads in the Home list and choose Add to Favorites. Only the temporary shortcuts change.
  - In An unavailable favorite, try removing Vault and adding Maps from Atlas. Dragging to reorder comes separately with Kit.
  - your turn: Is it clear which folder the menu acts on, even when another row is selected?
- 2026-12-28T10:21Z owner: I understand almost nothing of what you wrote.
- 2026-12-28T12:46Z agent: Should the right-click menu say “Add Desktop to Favorites” or just “Add to Favorites”?
  - In the Files preview, Documents is already selected. Right-click the Desktop folder in the list on the right. A yellow outline appears around Desktop while Documents stays highlighted.
  - The shorter label relies on that outline. Including the folder name makes the menu longer but tells you exactly which shortcut you’re adding.
- 2026-12-31T01:00Z agent, state: I’ll put the dragging you approved in T2060 into the Files preview. Home can move anywhere in Favorites and will always stay in the list. The menu will only add or remove shortcuts.
- 2026-12-31T01:07Z agent, iteration 3: Should the menu say “Add to Favorites” or “Add Desktop to Favorites”?
  - Close the old preview and press Open Preview. In the list on the right, right-click Desktop. The yellow outline shows which folder you’re adding while Documents stays selected. The longer label would name that folder in the menu too.
  - You can also drag Home below Downloads in Favorites on the left. Home can move anywhere and always stays in the list. Only sample shortcuts change.
- 2026-12-31T15:30Z agent, iteration 4: Should the menu say “Add to Favorites” or “Add Desktop to Favorites”?
  - In Add and remove favorites, leave Documents selected and right-click Desktop. The yellow outline marks the folder the menu acts on.
  - In An unavailable favorite, hover over Vault. Its icon and minus button replace the badge. The minus removes only the sample shortcut.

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
- 2026-12-27T20:48Z unblocked: Kit has the row menu in 465f1ecf6. Combine it with the List menu in a local design branch. Drag reordering still needs T2060 step two.
- 2026-12-27T20:48Z assigned: apps-store-writer
- 2026-12-27T20:48Z Apps reviewed the first T2193 designs. Documents stays selected in Home. The narrow sidebar shows A/Trips/Maps, B/Trips/Maps and Maps (Trips).
  - Use the proposed T2060 controls for the second iteration. Try Add and Remove together on temporary shortcuts before including drag reordering.
- 2026-12-27T20:49Z started
- 2026-12-27T20:49Z Combining the signed T2193 List menu with the new T2060 Sidebar menu on a separate design branch. The sample will keep Home fixed and offer removal for an unavailable shortcut. Drag reordering stays with Kit.
- 2026-12-27T20:51Z The Files type check passed. Both offscreen entries with T2060 at 465f1ecf6 stop in the Sidebar row template. Kit reports that only one prop may depend on a field ($tone, $ring). I am checking the component source and reporting this to Apps.
- 2026-12-27T20:52Z The two entries and independent menu presets are ready for a new Sidebar build. The editable shortcuts are in memory. Home stays outside that collection, and the unavailable Vault uses isOpenable plus a translated badge and badge label. Kept the failed drawings for Kit.
- 2026-12-27T20:52Z blocked: Waiting for Kit T2060 to repair the Sidebar row template so both menu examples can draw.
- 2026-12-27T20:53Z unblocked: Kit 3888a8edf has the correction for the two row styles. Redrawing both entries.
- 2026-12-27T20:53Z With Kit 3888a8edf the strict Files type check and both canvas entries now pass. Inspected light and dark at 980 and 680 points. The Vault label and Unavailable badge fit together, and the two Maps shortcuts show enough parents to distinguish them.
  - Additional offscreen presets show the separate Add and Remove menus, restoring Downloads and Atlas open without its shortcut. These are static drawings with generated data.
- 2026-12-27T20:54Z Signed local 7232eae84 on kit/t1690-favorite-menus above Kit 3888a8edf. Sent both entries and the menu drawings for Apps review.
  - In Add and remove favorites, remove Downloads in the sidebar, then add Desktop or restore Downloads from Home. In An unavailable favorite, Vault offers removal without opening, and Maps can become Atlas/Maps.
  - The examples use generated data and temporary shortcuts. No interaction checks, persistence or reordering yet. Preview registration and owner review remain with Apps.
- 2026-12-27T20:54Z I reviewed the signed Files change 7232eae84 above Sidebar 3888a8edf. Both light and dark drawings matched an independent render at 980 and 680 points.
  - In the menu examples, the outline follows Downloads while Home and Documents keep their selection. Vault still has a removal menu. The Maps entries show just enough parent names to tell them apart. These are staged states. Input and saved changes await review.
- 2026-12-27T20:54Z preview: canvas kit/t1690-favorite-menus: Apps/Files/Favorites/Add and remove favorites; Apps/Files/Favorites/An unavailable favorite
- 2026-12-27T20:54Z blocked: Waiting for the owner to review adding and removing shortcuts in iteration 2. Kit T2060 covers drag reordering separately.
- 2026-12-27T20:55Z The menu example uses sample names on disk. T2194 will check the translated standard folders separately. Kit recorded the remaining screen reader command gap in T2060. The menu key and Shift F10 are the proposed keyboard path.
- 2026-12-27T21:03Z Kit is tracking the screen reader menu command in T2195. The T1974 badge review now includes the case without a trailing button. The full German status still hides the name at 160 points.
  - The T2194 translated comparison is separate. Both menu entries in iteration 2 remain unchanged.
- 2026-12-27T22:16Z The Kit row menu proposed for desktop 46 matches the second preview. An unavailable folder can take keyboard focus and offer Remove from Favorites while the selected folder stays open.
  - The preview already supplies the row key and unavailable badge. Drag ordering and the screen reader command remain separate. The owner review still comes first.
- 2026-12-27T23:56Z Kit 96456b415 landed the sidebar row menu and isOpenable. I checked the component and menu against the reviewed example. An unavailable folder can keep its Remove action without taking the selection. Drag ordering and the screen reader command remain separate.
- 2026-12-28T02:43Z The T2193 List example at d7b8312b6 is part of this review. Recheck the clicked folder by key and distinguish removal of a shortcut from removal of the folder. Owner review, Kit integration and installed verification remain here.
- 2026-12-28T02:51Z assigned: apps-coordinator
- 2026-12-28T12:46Z unblocked: Clarifying the menu question from iteration 2. No design change requested yet.
- 2026-12-28T12:46Z The owner, 28 December 2026
  - “I understand almost nothing of what you wrote.”
  - I checked the preview and the two menu drawings. The earlier instructions mixed several examples together. A fresh reader understood the revised question about Desktop and Documents on the first reading. The preview has not changed.
- 2026-12-28T12:46Z blocked: Waiting for the owner to review the wording of the right-click menu in iteration 2. Kit tracks dragging to reorder favorites in T2060.
- 2026-12-31T01:00Z unblocked: The owner approved dragging in Kit T2060 and wants Home movable. Show this in the same preview as the context menus.
- 2026-12-31T01:00Z started: Combine the current shared sidebar and the two Files Favorites samples. Preserve the open question about menu wording.
- 2026-12-31T01:00Z The owner, 2026-12-30, in T2060
  - “Yes that works for the dnd. Not sure we need up/down in menu.”
  - “We should also let you move Home. Just won’t let you remove it.”
  - Kit is providing keyboard reordering separately. Use the shared drag behavior. Leave Move Up and Move Down out of the context menu.
- 2026-12-31T01:02Z The current Kit sidebar supports moving a favorite by its key, including to the end. The native module matches the new branch.
  - Files now has a shared menu for rename. I am adding the two shortcut actions to the current browser and keeping all edits in the sample data.
- 2026-12-31T01:04Z Both Files examples draw at 1× and 2× in light and dark. The Files type check and whitespace check passed.
  - Home uses the same movable rows as the other favorites, but the menu and the sample writer both exclude Home from removal. Vault stays dimmed, with room for its status at 680 points.
- 2026-12-31T01:05Z The offscreen examples use the Sidebar reorder callback to put Home last, Home before Vault and Downloads above Home. The open folder and selected item stay put, and Home has no Remove action.
  - The List menu outlines Desktop while Documents stays selected. A separate example restores Downloads from Home. The narrow window shows the removal menu for Vault and distinguishes A/Trips/Maps, B/Trips/Maps and Atlas/Maps.
  - These are drawings over temporary data. Input, persistence and account changes still await design approval.
- 2026-12-31T01:07Z preview: canvas kit/t1690-drag: Apps/Files/Favorites/Add and remove favorites; Apps/Files/Favorites/An unavailable favorite
- 2026-12-31T01:07Z I checked both previews at 39a3ae4ac3 and the examples with Home last, the menu on Desktop and the three Maps folders. Only the sample shortcuts change.
  - The reorder examples used Kit’s callback. Pointer, keyboard and saved order checks still follow design approval.
- 2026-12-31T01:07Z blocked: Waiting for review of the shortcut menu wording in iteration 3. Home can move anywhere in Favorites.
- 2026-12-31T02:32Z Kit included Option-Up and Option-Down in the desktop 83 candidate at e038e0c650. Iteration 3 already uses movable Home, no Remove for Home and no Move Up or Move Down items. Once the wording is settled, check both keys and the empty menu on the shared sidebar.
- 2026-12-31T03:49Z Desktop 83 on main handles Option-Up and Option-Down. Neither main nor the iteration 3 Files source has Move Up or Move Down menu items. Test both keys and persistence on the live sidebar after the wording review.
- 2026-12-31T07:05Z blocked: Should the Files menu say “Add to Favorites” or “Add Desktop to Favorites”? Leave Documents selected and right-click Desktop. Which wording makes clear which folder will be added?
- 2026-12-31T13:23Z The owner in T1974, December 31, on a favorite whose folder is away
  - I think I would try to avoid this altogether. Changing the icon and adding the button should be enough, and a tooltip can explain. At least for Files.
- 2026-12-31T13:23Z Use the changed icon and a Remove button only for a missing folder. Keep the context menu and omit the Unavailable badge at every width. Kit is adding a row tooltip in T1974. The wording of Add to Favorites is still open.
- 2026-12-31T13:24Z I checked iteration 3 at 39a3ae4ac3. The missing row already has the crossed folder icon. Its status for a screen reader currently comes from the word badge, and the row action handler only ejects disks.
  - Asked Kit to confirm how the tooltip will describe a missing folder to a screen reader. Keep the preview intact until the shared row can carry the explanation. Check that Remove acts on that shortcut alone.
- 2026-12-31T13:24Z Kit confirmed SidebarItem.tooltip in T1974. It takes localized text and doubles as the screen reader description. The implementation is still pending on kit/t1974-row-tooltip. When available, route the Remove action to the favorite and keep Eject specific to disks.
- 2026-12-31T15:26Z Kit supplied the row tooltip in desktop 87. Preparing a separate canvas with Kit’s tested sidebar from 81c25517e4. Keep iteration 3 in place until the new entry draws. The question about the Add label stays open.
- 2026-12-31T15:30Z preview: canvas kit/t1690-away: Apps/Files/Favorites/Add and remove favorites; Apps/Files/Favorites/An unavailable favorite
- 2026-12-31T15:30Z Posted iteration 4 from kit/t1690-away at d79d9a302f. The preview keeps Add and Remove in the context menus and adds a minus button to the missing Vault shortcut. The button and Eject use different actions. The sample edits only its own favorites.
  - The Files type check passed. I inspected offscreen results at 160 and 200 points, with light and dark appearances and both scales. The English, German and Korean trees name Vault and the Remove button separately. The tooltip supplies the row description. Hover, a real screen reader, keyboard and pointer use remain to check. No workflow started.

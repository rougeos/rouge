---
id: T2193
title: Files — Add a folder to Favorites from its List menu
status: done
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-28T02:44Z
parent: T1690
---

## Goal

Prepare the List side of the T1690 design using the existing Table context menu. Use generated folders and a temporary collection of Favorites. A folder in Home can become a Favorite even when the person has another row selected. Keep the original target, skip duplicate additions, and preserve names that distinguish matching folders.

Remove the withdrawn star. The sidebar menu and reordering come from Kit T2060. Leave those actions for the supported controls. Keep the existing preview registration unchanged.

## Done when

- [x] Stage Add to Favorites on an eligible folder from the List menu in a private design branch. Keep Home and duplicate folders out of the action. Opening a menu or changing a shortcut leaves the current folder alone.
- [x] Review the sample states with Apps in ordinary and narrow windows. Report which Kit interfaces the combined T1690 preview still needs. Leave interaction checks and integration until design approval.

## Log

- 2026-12-27T20:42Z started
- 2026-12-27T20:42Z I will use the real List context target and generated folders in a separate design branch, keeping the T1690 preview untouched. The sidebar menu and reordering stay with Kit.
- 2026-12-27T20:45Z The Table menu supplies the pressed key even when a different row is selected. I will use that key and its parent folder, leaving the selection alone.
  - No cached renderer exactly matches the branch base yet. Scoped type checking can proceed with existing dependencies.
- 2026-12-27T20:47Z The first strict Files type check passed. Both entries use generated listings and an in-memory writer. Home starts with Documents selected and Downloads available. The narrower example puts two Maps shortcuts with matching immediate parents beside a literal Maps (Trips).
- 2026-12-27T20:48Z Fetched the matching hosted Mac module from main at 263f8fea7, run 52166190585. The input check passed for this worktree. No Mac build is needed.
- 2026-12-27T20:49Z The exact renderer is now available. The 980 and 680 point entries drew offscreen in light and dark. I am preparing separate stills of the open menus under Kit’s Preview wrapper. The sidebar menu interface is available on Kit’s T2060 branch.
- 2026-12-27T20:49Z checked: Stage Add to Favorites on an eligible folder from the List menu in a private design branch. Keep Home and duplicate folders out of the action. Opening a menu or changing a shortcut leaves the current folder alone.
- 2026-12-27T20:49Z Signed local List design d7b8312b6 on kit/t2193-add-favorite. Shared the 980 and 680 point drawings with Apps, including open menu and added shortcut presets in both appearances.
  - The outline is on Downloads while Documents stays selected. The narrow example distinguishes A/Trips/Maps, B/Trips/Maps, Maps (Trips) and Atlas/Maps.
  - Kit 465f1ecf6 provides the separate Sidebar menu and isOpenable. Reordering remains with T2060. Interaction checks await approval.
- 2026-12-27T20:50Z Apps reviewed d7b8312b6 and its temporary Favorites controller. The menu acts on a single folder key in the live list and rechecks the target on action.
  - I drew both entries with the matching hosted renderer. All four images matched the handoff byte for byte. I also read the menu and post-addition examples. These are preset states.
  - T1690 combines the List and Sidebar menus. Kit dragging and the decision on narrow badges remain separate.
- 2026-12-27T20:50Z checked: Review the sample states with Apps in ordinary and narrow windows. Report which Kit interfaces the combined T1690 preview still needs. Leave interaction checks and integration until design approval.
- 2026-12-27T20:50Z blocked: The List example is with T1690 for combined review. The design is local. Verification and landing await approval.
- 2026-12-27T23:56Z T2060 landed the row menu in 96456b415. Use the row’s own key for Remove and keep the folder shortcut action in the List menu. The T1690 review and previews are unchanged.
- 2026-12-28T02:44Z done

## Result

The reviewed temporary List sample uses the clicked folder and excludes Home and duplicates. T1690 retains the combined preview and verification.

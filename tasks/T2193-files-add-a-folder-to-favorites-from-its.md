---
id: T2193
title: Files — Add a folder to Favorites from its List menu
status: queued
owner: apps-store-writer
area: apps
created: 2026-12-27
updated: 2026-12-27T20:42Z
parent: T1690
---

## Goal

Prepare the List side of the T1690 design using the existing Table context menu. Use generated folders and a temporary collection of Favorites. A folder in Home can become a Favorite even when the person has another row selected. Keep the original target, skip duplicate additions, and preserve names that distinguish matching folders.

Remove the withdrawn star. The sidebar menu and reordering come from Kit T2060. Leave those actions for the supported controls. Keep the existing preview registration unchanged.

## Done when

- [ ] Stage Add to Favorites on an eligible folder from the List menu in a private design branch. Keep Home and duplicate folders out of the action. Opening a menu or changing a shortcut leaves the current folder alone.
- [ ] Review the sample states with Apps in ordinary and narrow windows. Report which Kit interfaces the combined T1690 preview still needs. Leave interaction checks and integration until design approval.

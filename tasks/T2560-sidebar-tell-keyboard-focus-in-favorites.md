---
id: T2560
title: Sidebar — Tell keyboard focus in Favorites apart from focus on the divider
status: queued
owner: t2560-sidebar-focus
area: kit
created: 2026-12-29
updated: 2026-12-29T07:50Z
parent: T776
---

## Goal

In Files on image 23, open Home in Columns. In a folder outside Favorites, select a file in column two. Press Shift-Tab twice to reach Favorites with no matching row. Its yellow line looks like the divider. Press Shift-Tab once more to reach the real divider.

The installed check mistook the two twice. The difference matters because Return on the divider hides the sidebar. The separate Files fix in T776 keeps Return in Favorites from editing a filename.

Check Sidebar beside SplitView with no matching selection. Keep this in the shared control so other apps can rely on it too.

## Done when

- [ ] Make keyboard focus in the sidebar easy to distinguish from focus on the divider when no row matches. Check both states side by side and preserve the selected-row cue.

## Log

- 2026-12-29T07:50Z assigned: t2560-sidebar-focus

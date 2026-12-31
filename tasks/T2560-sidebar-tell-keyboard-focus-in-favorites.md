---
id: T2560
title: Sidebar — Tell keyboard focus in Favorites apart from focus on the divider
status: done
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-30T14:26Z
parent: T776
---

## Goal

In Files on image 23, open Home in Columns. In a folder outside Favorites, select a file in column two. Press Shift-Tab twice to reach Favorites with no matching row. Its yellow line looks like the divider. Press Shift-Tab once more to reach the real divider.

The installed check mistook the two twice. The difference matters because Return on the divider hides the sidebar. The separate Files fix in T776 keeps Return in Favorites from editing a filename.

Check Sidebar beside SplitView with no matching selection. Keep this in the shared control so other apps can rely on it too.

## Done when

- [x] Make keyboard focus in the sidebar easy to distinguish from focus on the divider when no row matches. Check both states side by side and preserve the selected-row cue.

## Log

- 2026-12-29T07:50Z assigned: t2560-sidebar-focus
- 2026-12-29T07:51Z started
- 2026-12-29T07:53Z e916ad1e30 on kit/t2560-sidebar-focus: with no row selected the keyboard stands on the first row that can be chosen; hosted jobs gh-52476615996 (arm64) and gh-52476629721 (x86_64) running. List and Table with nothing selected have the same fault by reading (their default ring around the list), in their own code: not changed.
- 2026-12-29T08:55Z checked: Make keyboard focus in the sidebar easy to distinguish from focus on the divider when no row matches. Check both states side by side and preserve the selected-row cue.
- 2026-12-29T08:55Z a695858663: hosted gh-52481339958 (arm64) and gh-52481355145 (x86_64) both JOB PASS: 711 PASS lines, no FAIL or UNJUDGED in main, menus, desktop, tables, lists, assistive, sidebar-rows, row-menu, row-menu-sidebar, row-reorder-sidebar, sidebar-badge, split-view, split-view-keys, kept-focus; node tests 288/0; tsc 0; sidebar.tsx as at the base turns 5 new lines red. Ready for the coordinator.
- 2026-12-29T08:56Z Ready for the 71st build: kit/t2560-sidebar-focus a695858663, read and its light picture looked at.
  - With no row chosen, the first row has the ring, never the whole sidebar; Down, Return and Space choose it.
  - 711 checks on each processor, none failed.
- 2026-12-29T10:37Z Joined into the 71st build (kit/joint-71). Its author's session has ended. Left: the coordinator's look at the canvas entry, the kit run 52498517696, and the landing.
- 2026-12-29T10:37Z assigned: kit-coordinator
- 2026-12-29T10:59Z done
- 2026-12-30T14:26Z Seen on the test PC with image 31 (desktop 77): this part of the visit list passes. What is left open went to the apps coordinator.

## Result

On main with the desktop's 71st build (7fa4482bd6). With no row chosen, the ring stands on the sidebar's first row and never around the whole sidebar.
The coordinator looked at its picture. Lists and tables follow in T2571.

---
id: T2195
title: Lists: a screen reader's own command opens a row's menu
status: done
owner: t2060-lists
area: kit
created: 2026-12-27
updated: 2026-12-29T03:19Z
parent: T1670
---

## Goal

A row of a table or a sidebar has a menu. With a pointer it is a secondary press, with the keyboard the menu key or Shift F10.

A person who uses a screen reader has a command of their reader for the same: on a Mac VoiceOver's "open the shortcut menu", on Linux the action "show menu" of the element. Our rows do not offer it, so nothing happens. The keys work with a reader too, so nobody is shut out; it is the usual way that is missing.

The renderer tells the system which actions an element has. "Show menu" is to be one of them for an element that has a context menu, and it does what the secondary press does, for that row.

Found while the sidebar got its menus (T2060). The apps' coordinator has an example in Files.

## Done when

- [x] A screen reader's own command for a menu opens the menu of the row it is on, in a table and in a sidebar, on Linux
- [x] The same on macOS, by VoiceOver's command for a menu
- [x] It is checked on both, seen failing first

## Log

- 2026-12-28T22:07Z assigned: t2060-lists
- 2026-12-28T22:08Z started
- 2026-12-28T22:08Z The renderer passes the action on already (a node with a secondary press gets ShowContextMenu and performs it); neither the Linux nor the macOS adapter offers it to the system. So a patch on the pin is needed, in the two adapters only. Told the coordinator and t1118-zoom.
- 2026-12-28T23:50Z macOS heard on the test machine with VoiceOver: green, and seen failing without the patch (table and sidebar). Two faults it found, repaired on the fork: a table's cell now opens its row's menu (VoiceOver is on cells), and a chosen row offers its menu again (it lost it with the press). Fork kit/t2195-show-menu 2b8a0140 (4 commits), kit/t2195-show-menu 9c02f683. Linux: 44/0, 42/0, table-rows 35/0 (gh-52408558689), red gh-52408580015. Fork unit tests not run. Waiting on nothing.
- 2026-12-28T23:51Z checked: A screen reader's own command for a menu opens the menu of the row it is on, in a table and in a sidebar, on Linux
- 2026-12-28T23:51Z checked: The same on macOS, by VoiceOver's command for a menu
- 2026-12-28T23:51Z checked: It is checked on both, seen failing first
- 2026-12-28T23:51Z Items ticked. Item 3 on macOS is a VoiceOver trial by hand on the test machine (no automated macOS check is in the repository). Ours is at kit/t2195-show-menu with the two sentences written as they are once the patch is pinned.
- 2026-12-29T00:31Z In the 68th joint tree, with the renderer's pin pin-2026-12-28i. Both processors green whole (gh-52412940524, gh-52412957952).
- 2026-12-29T01:25Z The stored screen-reader tree of the controls has the new action of an element with a context menu (part assistive, the one line that changed). It is in the desktop's 68th build.
- 2026-12-29T01:47Z blocked: Done; waits for the landing of the desktop's 68th build alone.
- 2026-12-29T03:19Z done

## Result

A screen reader's own command opens a row's menu, in a table and in a sidebar.
On main with the desktop's 68th build (fbf812412d), whose whole run was read on arm64, x86_64 and macOS.

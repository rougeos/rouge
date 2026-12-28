---
id: T2195
title: Lists: a screen reader's own command opens a row's menu
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T20:57Z
parent: T1670
---

## Goal

A row of a table or a sidebar has a menu. With a pointer it is a secondary press, with the keyboard the menu key or Shift F10.

A person who uses a screen reader has a command of their reader for the same: on a Mac VoiceOver's "open the shortcut menu", on Linux the action "show menu" of the element. Our rows do not offer it, so nothing happens. The keys work with a reader too, so nobody is shut out; it is the usual way that is missing.

The renderer tells the system which actions an element has. "Show menu" is to be one of them for an element that has a context menu, and it does what the secondary press does, for that row.

Found while the sidebar got its menus (T2060). The apps' coordinator has an example in Files.

## Done when

- [ ] A screen reader's own command for a menu opens the menu of the row it is on, in a table and in a sidebar, on Linux
- [ ] The same on macOS, by VoiceOver's command for a menu
- [ ] It is checked on both, seen failing first

---
id: T2613
title: Desktop: the dock is reached by the keyboard
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-29
updated: 2026-12-29T12:10Z
parent: T2602
---

## Goal

No key leads to the dock. Whoever works by the keyboard alone, with a screen reader or without, cannot reach its folders, its menus and what is only there (T2602, row 3).

macOS uses Control-F3 for it, and the arrows, Return and Escape from there. Our behaviour follows macOS (D63), so that is the start of the design.

## Done when

- [ ] A key brings the keyboard to the dock, arrows go through it, Return opens, a key opens an item's menu and Escape leaves
- [ ] The key is one that no app of ours uses, and it stands in the list of shortcuts

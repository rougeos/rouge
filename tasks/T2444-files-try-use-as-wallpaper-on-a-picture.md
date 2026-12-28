---
id: T2444
title: Files — Try Use as Wallpaper on a picture
status: queued
owner: apps-coordinator
area: apps
created: 2026-12-28
updated: 2026-12-28T17:44Z
blocked: Waiting for the reviewed wallpaper setting in T1528 to land on main. Try the Files menu after Kit 65.
parent: T1528
---

## Goal

Kit proposed a way to change the desktop picture while browsing in Files. Try “Use as Wallpaper” in the context menu of one supported picture after Kit 65.

The desktop keeps its own copy (T1528). Files should pass the chosen path to Kit and let the desktop report whether the change worked. Leave the command out where the desktop has no wallpaper service.

The menu is a proposal. The wallpaper page in Settings remains part of T372.

## Done when

- [ ] Review the menu with the owner on a single picture. Check which picture it names when another row is selected, and what the menu offers for a folder or several items.
- [ ] Use the desktop’s own wallpaper setting. Check a missing or damaged picture and a full disk. Explain why the change failed and leave the old wallpaper in place.
- [ ] After design review, check both Linux architectures and the installed desktop. Set a picture, move the original, then sign in again and check that the wallpaper remains.

## Log

- 2026-12-28T17:44Z blocked: Waiting for the reviewed wallpaper setting in T1528 to land on main. Try the Files menu after Kit 65.

---
id: T2060
title: Sidebar — Reorder Favorites by dragging and open the menu for a particular row
status: queued
owner: kit-coordinator
area: kit
created: 2026-12-27
updated: 2026-12-27T12:54Z
parent: T1690
---

## Goal

The owner in Files T1690, 27 December 2026

“We won't do this with a button, but instead with a context menu. Both to add and remove.”

“We will need re-ordering support. Let's make sure we build dnd support at the kit level.”

With Home selected, open the context menu for Downloads to remove the shortcut. Drag Projects above Documents to change the order. Neither action opens or moves a folder.

Sidebar currently exposes selection, expansion and trailing actions. Files needs the menu to know which row was targeted and an accessible way to reorder. Reuse Kit’s drag support (D233). T1627 concerns dragging between apps.

## Done when

- [ ] Show a row menu for a favorite without opening its folder, including an unavailable folder. Support keyboard use.
- [ ] Show the destination between rows. Reorder inside Favorites only, preserving selection by key. Escape and invalid drops leave order unchanged.
- [ ] Let Apps know which shared controls to use and how to try the Files example.

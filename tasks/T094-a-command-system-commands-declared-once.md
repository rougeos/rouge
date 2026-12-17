---
id: T094
title: A command system: commands declared once, with their shortcuts, that menus are built from
status: queued
owner: kit coordinator
area: kit
created: 2026-12-17
updated: 2026-12-17T22:15Z
---

## Goal

The owner, 2026-12-17: "we'll need a command system similar to what was built for [the reference app] so that we can easily declare shortcut mappings and populate menus based on that." An app declares its commands once (an id, a title, a shortcut per platform, when it is enabled or ticked, what it does); key handling, the menu bar, context menus and anything else that lists actions are built from those declarations, so a shortcut and its menu item cannot disagree. It is also the natural source for what an app publishes to the shell's global menu bar (D80), and the declared-menu fallback for apps that publish nothing (T083) is the same idea seen from outside. Today the pieces are separate: the desktop prototype's menus come from one definition of its own, components show shortcuts in the platform's notation, and each prototype handles its keys by hand (the Files prototype's gaps against Finder are in T081).

## Done when

- [ ] The reference app's command system studied (read only) and what we take from it written down, without its source or names in tracked files.
- [ ] A design in spec 13: how a command is declared in TSX and in Rust, shortcuts per platform, enabled and ticked state, scopes (app, window, focused element), how menus and context menus are built from it, and how it reaches the shell's menu bar; put to the owner where it has choices that are theirs.
- [ ] Built in the framework with checks, and the Files, Messages and desktop prototypes and the Tasks app moved onto it.
- [ ] Checked by the coordinator and on main.

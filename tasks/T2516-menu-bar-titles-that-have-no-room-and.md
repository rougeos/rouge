---
id: T2516
title: Menu bar — Titles that have no room, and menus that an app fills only as they open
status: in-progress
owner: t741-commands
area: kit
created: 2026-12-29
updated: 2026-12-29T02:30Z
parent: T741
---

## Goal

The bar shows the menus of the app in front (T2369). Two things are missing before apps from other makers can use it, so both come before the desktop takes the name com.canonical.AppMenu.Registrar: from then on Qt and Electron take the menus out of their own windows, and the bar is the only place left for them.

Titles with no room. An app with eleven menus has its last title under the player when something plays, and on a narrow screen the last ones are cut. Nobody can reach a title that is cut.

Menus that an app fills only as they open. The bar reads a menu whole when it opens, with the menus in it. Electron fills a menu inside a menu only as that one opens, so its row is gray today.

What is there already: the reader asks an app to show its menus for the launcher's list of commands (AboutToShow), and the status icons' menus fill the empty ones in the same way (T2301).

The entry to start from is "Menu bar: the app's menus" in the canvas.

## Done when

- [ ] The titles that have no room in the bar can still be reached, by the pointer and by the keys, also while something plays. How that looks was designed with the owner in an entry of the canvas before it was checked
- [ ] A menu inside a menu that an app fills only as it opens shows its items, for one of our stand-ins and for an Electron app on a hosted runner. The app is told that it opened and that it closed
- [ ] An app that does not answer for such a menu holds up neither the menu it is in nor the rest of the bar
- [ ] Each new check was seen to fail once, and the parts are green on arm64 and x86_64

## Log

- 2026-12-29T02:30Z started
- 2026-12-29T02:30Z Begun with the menus in a menu, on kit/t2516-late-menus over kit/t2369-bar-menus. The titles that have no room need the owner's choice of a look, so they come as an entry after it

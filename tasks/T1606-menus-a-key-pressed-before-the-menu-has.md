---
id: T1606
title: Menus: a key pressed before the menu has the keyboard reaches it
status: in-progress
owner: t1584-lost-key
area: kit
created: 2026-12-26
updated: 2026-12-26T12:29Z
parent: T1584
---

## Goal

A key pressed after a menu was asked for, and before the menu has the keyboard, reaches the menu and not the window.

With T1584's two repairs a key after the menu's first picture is lost in about 0.4 of 100 presses in the plain scene, and none in the exact one. A key before the first picture is still lost about half the time.

Most of these are sent by the compositor to the window, since it still has the keyboard then. The app knows that a menu is opening, so it can hand the key on. Eight losses came with the menu already holding the keyboard. Their cause is not known.

## Done when

- [ ] The eight losses with the menu holding the keyboard are traced to their cause
- [ ] Keys that reach the window while its menu is opening are handed to the menu, in order, and to nothing else
- [ ] No loss in 5,000 presses in each scene, before the first picture and after it
- [ ] A key that opens nothing, and a menu that never comes, leave the window's typing as it was

## Log

- 2026-12-26T12:29Z started
- 2026-12-26T12:29Z Tracing the losses with the menu holding the keyboard: the click-then-key trial, plain scene, after the picture only, wire and hold traces kept (gh-51947876168).

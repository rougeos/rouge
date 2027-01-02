---
id: T3176
title: A window's shortcuts still act while a menu is open
status: queued
owner: kit-coordinator
area: kit
created: 2027-01-02
updated: 2027-01-02T01:19Z
---

## Goal

With a menu open (Terminal's sessions menu, seen on our desktop), a shortcut of the window still runs: Command-W closes the pane behind the menu while the menu stays open.

Smallest case: a window with a menu and a command with a shortcut; open the menu, press the shortcut. Wanted, as for a dialog: nothing behind the menu acts. It is the library's to settle, not each app's. Found in T3156; blocks nothing.

## Done when

- [ ] A window's shortcut does not act behind an open menu, or it is decided that it should

## Log

- 2027-01-02T01:19Z Decided by Kit: as on a Mac, an open menu has the keyboard to itself. No shortcut of the window acts while one is open, and it does not close the menu either. To see in the same piece: the keys that the desktop keeps for itself (the switch of apps, the lock) go on working. For Desktop 98, with the other keys (T3168)

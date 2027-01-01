---
id: T2981
title: Menu bar: our own apps in a sandbox show their menus
status: in-progress
owner: t-sandbox-menus
area: kit
created: 2027-01-01
updated: 2027-01-01T01:57Z
parent: T741
---

## Goal

Our own apps that run in a sandbox (Terminal, Notes, Cosmos) show their menus in the bar at the top, and their commands in the launcher.

Today the bar shows only such an app's name. Found by the apps coordinator on TEST image 37: in Terminal, Select All and Clear History have no shortcut, so nobody can reach them.

**The owner's decision** (D489, 2026-12-30): every app shows its menus with no question, while it is in front. Two gates from before that decision are still shut:

- The compositor offers the place where a window says where its menus are to programs in no sandbox only (`desktop/compositor/src/globals.rs`).
- An app in a sandbox cannot see that the desktop's reader of menus, `com.rougeos.Menus`, is there. Its package must ask for that right, and our apps' packages do not.

T2300 is the same for apps from the store, made with other toolkits. This task is for our own, and comes first.

## Done when

- [ ] An app of ours in a real sandbox shows its menus in the bar, and an item chosen there runs, seen on both processors
- [ ] Its commands are found in the launcher while it is in front
- [ ] An app in a sandbox cannot say menus for another app's window, and cannot read or press another app's menus: each tried and refused
- [ ] Both outside readings of the compositor's opening are read and judged before it lands
- [ ] Seen on an image: Terminal, Edit, Clear History

## Log

- 2027-01-01T01:53Z started
- 2027-01-01T01:53Z Started: read the design, the compositor gate, the reader and Flatpak's bus filter. Plan: open the gate with bounds, checks, then try a real Flatpak sandbox on a hosted runner.
- 2027-01-01T01:57Z Built: gate open with bounds (names, 256 objects a connection, address changes at most four a second), a change said by a signal with two numbers, the package asks to see the desktop's reader. Checks running on hosted runners, and a real Flatpak sandbox run.

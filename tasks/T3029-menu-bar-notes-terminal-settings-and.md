---
id: T3029
title: Menu bar: Notes, Terminal, Settings and Task Manager show their name twice
status: queued
owner: apps-coordinator
area: apps
created: 2027-01-01
updated: 2027-01-01T18:56Z
parent: T2981
---

## Goal

Seen on image 39, installed: the menu bar reads “Notes Notes File” and “Terminal Terminal File Edit”.

The desktop puts the name of the app in front in the bar, with a menu of its own under it: Hide, Hide Others, Show All and Quit (T2537). Four of our apps add a menu of the same name that holds only Quit. It was made before the desktop had its own, and it can be seen since the menus of apps in a sandbox are in the bar (T2981). Files and Preview have no such menu and look right.

Take the menu out of the four apps. Command-Q and Quit in the desktop’s menu go on working.

## Done when

- [x] The bar shows each app’s name once, for all four
- [ ] Command-Q and Quit under the app’s name quit each of them; on a Mac the app menu is as before
- [x] Seen on an installed image

## Log

- 2027-01-01T10:40Z Not by taking the menus out of the apps: an app with a window answers Command-Q only where its menus have Quit. Kit leaves such a menu out of the bar instead (T3030). This task stays for the look at the four apps on an installed image.
- 2027-01-01T18:56Z Image 42, x86_64 hosted (runs 53171655252, 53174051692): the bar shows Notes, Terminal, Settings and Task Manager once each. Control-Q and Quit quit Notes, Settings and Task Manager; Terminal quits by Control-Shift-Q and Quit Terminal. The Mac's app menu was not looked at.
- 2027-01-01T18:56Z checked: The bar shows each app’s name once, for all four
- 2027-01-01T18:56Z checked: Seen on an installed image

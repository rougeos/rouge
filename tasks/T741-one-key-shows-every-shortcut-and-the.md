---
id: T741
title: One key shows every shortcut, and the quick launcher finds an app's menu items
status: queued
owner: kit coordinator
area: kit
created: 2026-12-23
updated: 2026-12-23T11:01Z
---

## Goal

The owner, 2026-12-23, answering the review of Omarchy (T607): "One key shows shortcuts is nice to add to the framework. Having an app's menu items show in the quick launch is a nice add (let's try it!)."

Two uses of one thing: the commands an app declares (T094, D220), with their names, shortcuts and places in its menus, reach the desktop.

- **One key shows every shortcut** of the focused app and of the desktop, searchable, and runs the one picked.
- **The quick launcher (T143) finds the focused app's menu items** beside apps and files, shows where each one is in the menus, and runs it. This is a trial: the owner judges it in use.

What to settle in the design: how an app hands its commands to the desktop (ours first; other toolkits' apps only where they already publish a menu, Q161), that an app without the focus is never asked or run, how a result says which app it belongs to, and what a disabled command looks like.

## Done when

- [ ] The interface between an app and the desktop is written: what an app says of its commands, when, and what the desktop may ask it to do
- [ ] A design round in the canvas for the list of shortcuts, and one for menu items in the quick launcher, each judged by the owner
- [ ] Built for our own apps, checked by behavior, and the owner has said whether menu items stay in the quick launcher

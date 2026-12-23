---
id: T741
title: One key shows every shortcut, and the quick launcher finds an app's menu items
status: in-progress
owner: t194-overlays
area: kit
created: 2026-12-23
updated: 2026-12-23T22:54Z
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

## Log

- 2026-12-23T22:47Z assigned: t194-overlays
- 2026-12-23T22:48Z started
- 2026-12-23T22:54Z The page is written: kit/docs/proposals/app-commands-on-the-desktop.md, on kit/t741-shortcuts-page. No code and no picture.
  - At the key, the compositor asks the window that has the keyboard, once, over that app's own connection. The app answers with one list, and the launcher names a row of it to run.
  - Found on the way: none of our apps declares a menu (Files has five commands), so the trial in the launcher needs menus in Files first. Copy and Paste picked from outside do not reach a text field yet. The core keeps one list of commands a program, not one a window.
  - Three questions are the owner's, each with a pick. The first touches D151.

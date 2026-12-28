---
id: T2367
title: Apps: only the desktop reaches an app's menu
status: in-progress
owner: os-coordinator
area: os
created: 2026-12-28
updated: 2026-12-28T11:13Z
parent: T741
---

## Goal

Only the desktop can read or press the menu of an app. No other app in a sandbox can.

The owner decided on 2026-12-28 (through the lead coordinator) that our own apps show their menus the way other Linux apps do, over the message bus (T741, D151). So the base has to hold that one app never reaches another app's menu.

Example: a game must not be able to press "Delete account" in the menu of your mail app, nor read the names of the files in its "Open recent".

Kit's page is kit/docs/proposals/app-commands-on-the-desktop.md on its branch kit/t741-dbusmenu.

## Done when

- [ ] The five questions of Kit's author are answered from the source of the versions we ship, each with the file it was read in
- [ ] Seen on an image: an app in a sandbox tries another app's menu by its own name and by its connection's number, and is refused; the desktop's own way works
- [ ] Seen on an image: only the desktop can own the name under which menus are registered
- [ ] What a permission to talk with another app gives over its menu is written down, and what our list of permissions does about it

## Log

- 2026-12-28T11:11Z started
- 2026-12-28T11:13Z Kit's five questions and the three further ones are answered from the sources at our pins, in build/t2367/answers.md (read, not tried). An image test is proposed there and not begun; waiting for the OS coordinator.

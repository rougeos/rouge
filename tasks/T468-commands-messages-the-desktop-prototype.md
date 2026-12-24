---
id: T468
title: Commands: Messages, the desktop prototype's menus and the Tasks app moved onto the command system
status: in-progress
owner: t468-commands
area: kit
created: 2026-12-22
updated: 2026-12-24T04:56Z
---

## Goal

The command system is on main (T094) with Files on it. Three of our own programs still write their keys, buttons and menus by hand:

- Messages (send, compose, search);
- the desktop prototype's own menus (the shell's menu and its own Select All), though it already draws each app's bar from its registry;
- the Tasks app, which has one command (send an answer) and nothing else.

Until they move, a shortcut or a menu item in them is declared twice, and the menu bar on our desktop shows nothing for them that the app did not write by hand.

## Done when

- [ ] Messages, the desktop prototype's own menus and the Tasks app declare their actions as commands; their keys, buttons and menus come from the declarations; no key handler written by hand is left for an action a command covers.
- [ ] A behaviour check for each: a shortcut and its menu item run the same handler, and the menu item is disabled exactly when the command is.
- [ ] Checked by the coordinator and on main.

## Log

- 2026-12-24T04:33Z assigned: t468-commands
- 2026-12-24T04:34Z started
- 2026-12-24T04:48Z Committed and pushed kit/t468-commands: Messages, desktop menus and Tasks on commands; item() takes isDestructive (coordinator's yes). Three behaviour checks written. Next: a hosted job.
- 2026-12-24T04:56Z The change at cb465e0be read whole by the coordinator: accepted once gh-51512251238 is green, its three checks seen to fail among it. No change asked.

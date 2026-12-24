---
id: T468
title: Commands: Messages, the desktop prototype's menus and the Tasks app moved onto the command system
status: done
owner: t468-commands
area: kit
created: 2026-12-22
updated: 2026-12-24T07:44Z
---

## Goal

The command system is on main (T094) with Files on it. Three of our own programs still write their keys, buttons and menus by hand:

- Messages (send, compose, search);
- the desktop prototype's own menus (the shell's menu and its own Select All), though it already draws each app's bar from its registry;
- the Tasks app, which has one command (send an answer) and nothing else.

Until they move, a shortcut or a menu item in them is declared twice, and the menu bar on our desktop shows nothing for them that the app did not write by hand.

## Done when

- [x] Messages, the desktop prototype's own menus and the Tasks app declare their actions as commands; their keys, buttons and menus come from the declarations; no key handler written by hand is left for an action a command covers.
- [x] A behaviour check for each: a shortcut and its menu item run the same handler, and the menu item is disabled exactly when the command is.
- [x] Checked by the coordinator and on main.

## Log

- 2026-12-24T04:33Z assigned: t468-commands
- 2026-12-24T04:34Z started
- 2026-12-24T04:48Z Committed and pushed kit/t468-commands: Messages, desktop menus and Tasks on commands; item() takes isDestructive (coordinator's yes). Three behaviour checks written. Next: a hosted job.
- 2026-12-24T04:56Z The change at cb465e0be read whole by the coordinator: accepted once gh-51512251238 is green, its three checks seen to fail among it. No change asked.
- 2026-12-24T05:12Z gh-51512251238 read by the coordinator: 343 and 119 checks pass, none fails, 226 pictures unchanged. Of six deliberate faults five are caught; with the sixth (the desktop draws a registry of its own) the check stopped without a verdict, which is being repaired.
- 2026-12-24T05:12Z gh-51512251238: parts 343 PASS, tasks 119 PASS, 0 FAIL; 226 pictures, none differ; types and unit tests pass.
  - Faults: four caught by the commands checks. New Task never enabled was caught by shortcut.not-from-new-task (the dialog never opened, so the part did not reach the commands check).
  - Desktop's own registry: the check stopped on an open menu instead of failing; fixed, one more hosted job with that fault alone.
- 2026-12-24T05:16Z gh-51515675839 (c3bf7fe0e): the desktop checks alone 20 PASS, 0 FAIL; with the desktop's own registry fault 18 PASS, 2 FAIL, both commands checks. Head c3bf7fe0e reported to the coordinator; the full run is the joint tree's.
- 2026-12-24T05:16Z checked: Messages, the desktop prototype's own menus and the Tasks app declare their actions as commands; their keys, buttons and menus come from the declarations; no key handler written by hand is left for an action a command covers.
- 2026-12-24T05:16Z checked: A behaviour check for each: a shortcut and its menu item run the same handler, and the menu item is disabled exactly when the command is.
- 2026-12-24T05:20Z Accepted at c3bf7fe0e and merged into the next tree. gh-51515675839 read: the desktop's checks 20 pass, none fails; with the desktop's own registry put back both new checks fail, as they should.
- 2026-12-24T07:44Z checked: Checked by the coordinator and on main.
- 2026-12-24T07:44Z done

## Result

On main in c0b419189; kit run 51534947132 and desktop run 51534951840, read job by job.

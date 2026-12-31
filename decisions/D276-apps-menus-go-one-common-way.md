---
id: D276
title: Our apps give their menus to the desktop the way Qt apps do, and no app reads another's
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D489]
refines: [D151]
specs:
  - specs/00-vision.md
  - specs/02-desktop-environment.md
---

# D276: Our apps give their menus to the desktop the way Qt apps do, and no app reads another's

Our apps hand their menus to the desktop by DBusMenu, over the session's message bus, as Qt apps already do. The desktop has one way for all apps. No app may read or press another app's menu, and a menu can change while its window is open.

**Status:** decided by the owner on 2026-12-28, in task T741. Designed, not built.

## Context

[D151](D151-global-menus.md) said to support the proposed standard for global menus early, so that our apps have one. The top menu bar and the launcher both need an app's menus. The standard is not agreed yet. It only says which window a menu belongs to; the menu itself travels by DBusMenu or in GTK's own form.

## The options

1. **A small protocol of our own** for our apps, over the connection their window already has, and reading what other apps send. Only the desktop could ask. The coordinator recommended it.
2. **The proposed standard** for our apps too. Any program on the person's session could read an app's menu and run its items.
3. **DBusMenu for every app,** ours included, with the menu kept from other apps. Chosen.

## The owner's answers

To the question of the protocol:

> Ok. We can do that. Use our own standard as part of windows API, and also support the DBus one. We should also prevent other apps from reading the menu of a different app. We should also make sure that our protocol allows updating the menu while the window is already open (to remove an item, or gray out).

The choice was looked at again a few minutes later, and the owner decided against a protocol of our own: use the existing standard for our apps too, keep other apps out, and take the proposed standard later if it is finalized. An app declares its commands and menus, and the framework sends them by itself. The task records this second decision as passed on, not in the owner's own words.

## Why

No reason for the change was recorded. What stays from the first answer: no app reads another app's menu, and a menu changes while its window is open.

## What it costs

- Keeping other apps out is work of our own, in the framework and in the system.
- Apps built on GTK 4 or Electron send no menu today, and have none in the bar or the launcher.
- Whether Qt tells our compositor which window a menu belongs to has to be tried before anything relies on it.

## What it replaces

It takes the place of D151's proposed standard for our apps. D151's other points stand.

## Links

- [02-desktop-environment.md](../specs/02-desktop-environment.md)
- [D220](D220-the-command-system-shortcuts-apart-conflicts-throw-in-development-camelcase-ids.md): how an app declares its commands

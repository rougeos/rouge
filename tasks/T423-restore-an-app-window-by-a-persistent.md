---
id: T423
title: Restore an app window by a persistent key across relaunches
status: queued
owner: kit coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T04:18Z
parent: T112
---

## Goal

Files and Messages need the desktop to match each restored window to its own screen and layout, even if two windows reopen in reverse order. The app keeps a stable key and its working state in SQLite.

Design the framework and desktop handoff with T112 and T122. Review the principles and the restart protocol with the owner before implementing. See Apps T412.

## Done when

- [ ] Define trusted app identity plus window key, placement before the first live frame and behavior when a display is absent or changes.
- [ ] Check two windows of one app, changed launch order and an unplugged display without losing the preferred placement.

## Log

- 2026-12-22T04:18Z The owner's goal, relayed by the apps' coordinator from T412, 2026-12-21: "The compositor should also be able to restore apps and their windows on restart, like macOS does. Let's add it as a goal and notify the kit coordinator."
  - So the brick is wider than putting back windows that apps reopen themselves: the desktop also starts the apps again that were open.
  - The coordinator's first reading of the parts, to be designed and shown to the owner before building: the session remembers which apps were running and starts them again (it is what starts programs today, spec 34); each app restores its own windows and their content from its database; the compositor puts each window back where it was by the app's identity and the window's key. An app that does not restore itself is still started, with a fresh window in its old place.
  - Open, for the design: which restarts count (signing in again, a restart of the machine, an update, a compositor crash), the person's control over it, and other toolkits' apps.

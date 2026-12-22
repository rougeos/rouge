---
id: T423
title: Restore an app window by a persistent key across relaunches
status: queued
owner: kit coordinator
area: kit
created: 2026-12-22
updated: 2026-12-22T04:17Z
parent: T112
---

## Goal

Files and Messages need the desktop to match each restored window to its own screen and layout, even if two windows reopen in reverse order. The app keeps a stable key and its working state in SQLite.

Design the framework and desktop handoff with T112 and T122. Review the principles and the restart protocol with the owner before implementing. See Apps T412.

## Done when

- [ ] Define trusted app identity plus window key, placement before the first live frame and behavior when a display is absent or changes.
- [ ] Check two windows of one app, changed launch order and an unplugged display without losing the preferred placement.

---
id: D258
title: The desktop draws from one database, and the compositor stays outside it
status: decided
date: 2026-12-27
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D41]
specs:
  - specs/10-reactive-data.md
---

# D258: The desktop draws from one database, and the compositor stays outside it

The menu bar, the launcher, the dock, the Control Center and the notifications all read one database with live queries. It holds the desktop's own state and copies of what the system says, such as the volume, the battery and the focused app. The compositor, the program that draws and moves the windows, does not use it. It sends its state in.

**Status:** decided by the owner on 2026-12-27, in task T1868. Notifications and Do Not Disturb are in a database since before; the rest is not built.

## Context

Our apps draw their screens from live queries on SQLite ([D41](D041-react-like-ui-framework.md)). In the desktop only the notifications did. Volume, battery, focused app and the list of apps were read live, by each part for itself, and each new part had to invent its own storage. The owner asked:

> Can we have a single db that drives the main DE UI, including notifications, and other states we'll need?

## The options

1. **One database for everything the desktop's program draws** (chosen). It lives in memory. Two files stand behind it: one that backups keep, with pins, layout and the launcher's history, and one that they do not, with what notifications say.
2. **Each part goes on keeping its own.** Nothing to build now, and every new part invents its own storage.

## The owner's answer

> Yes. But why is the compositor separate? Is that managed by the core lib we use?

## Why the compositor is separate

The library we build it with does not ask for it. It is our choice. Every window on the screen goes through the compositor, so when it ends, all apps lose their windows. It therefore holds as little as possible that can crash or wait. The desktop's program can end and come back while the windows stay.

## What it costs, and what follows

- **The system's services stay the source of truth.** A change of the volume is a request to the sound service, and the database shows the value that comes back.
- **A copy can be late.** What must never be wrong or late, such as the lock, is the compositor's and does not depend on the database.
- **The compositor keeps a small file of its own** for where windows were.
- **A slow, full or broken disk must not hold up a picture.** That has to be seen in a check.

## Links

- [Spec 10](../specs/10-reactive-data.md): how a screen reads its data
- [D256](D256-notifications-stay-a-week.md): how long notifications stay

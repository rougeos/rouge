---
id: T2124
title: Settings portal: a change made while it restarts reaches the apps
status: queued
owner: queued: after T1796's step 3
area: kit
created: 2026-12-27
updated: 2026-12-27T16:08Z
---

## Goal

Apps follow light and dark, less motion and soon the key for shortcuts through the settings portal. They read a value once at their start, and then listen for changes.

A change that is made while the portal's program is away, for a restart or an update, is told to nobody. The app keeps the old value until the next change. Found by reading the renderer while T1796 was built; not yet seen happen.

To try first: our own portal program tells all its values once after it starts, and again when the front end comes back. That would serve the apps of every toolkit, not only ours. A change in the renderer is the second choice.

## Done when

- [ ] A change of light and dark, and of the key for shortcuts, made while the portal's program or its front end is down reaches a running app of ours and a GTK 4 app within a second of its return
- [ ] An app that started while no portal answered follows the settings once one does, or the page says why not
- [ ] A check of the portal ends each of the two programs, changes the file meanwhile, and is seen red without the repair

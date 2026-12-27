---
id: T2124
title: Settings portal: a change made while it restarts reaches the apps
status: in-progress
owner: t1796-command-key
area: kit
created: 2026-12-27
updated: 2026-12-27T18:43Z
---

## Goal

Apps follow light and dark, less motion and soon the key for shortcuts through the settings portal. They read a value once at their start, and then listen for changes.

A change that is made while the portal's program is away, for a restart or an update, is told to nobody. The app keeps the old value until the next change. Found by reading the renderer while T1796 was built; not yet seen happen.

To try first: our own portal program tells all its values once after it starts, and again when the front end comes back. That would serve the apps of every toolkit, not only ours. A change in the renderer is the second choice.

## Done when

- [ ] A change of light and dark, and of the key for shortcuts, made while the portal's program or its front end is down reaches a running app of ours and a GTK 4 app within a second of its return
- [ ] An app that started while no portal answered follows the settings once one does, or the page says why not
- [ ] A check of the portal ends each of the two programs, changes the file meanwhile, and is seen red without the repair

## Log

- 2026-12-27T18:17Z assigned: t1796-command-key
- 2026-12-27T18:18Z started
- 2026-12-27T18:18Z Read before any code: our portal program already tells every value once when it starts (settings.rs, announce). So the case left is the front end restarting while ours runs, and a first read slower than the reader waits. Plan sent to the Kit coordinator.
- 2026-12-27T18:29Z Seen red and green (trial run 52151874796, front end 1.22.2): without the repair a change made while the front end was away reached nobody (0 of 20; plain, sandboxed by proxy, libadwaita); with it 20 of 20. A restart of our program alone was already heard. The portal's check has the case: 1 FAIL without, all passed with. Desktop run for clippy and the whole portal check started.
- 2026-12-27T18:38Z Portal job of desktop run 52152576960 on 00e191a3c is green (clippy, unit tests, the whole check); the rest of the run cancelled, it judged nothing of this change. Handed in: kit/t2124-portal-retell at 73403bfe6 (the last commit is the page alone).
- 2026-12-27T18:43Z Read and accepted (73403bfe6): joined to the forty-fourth. The bus's own word that a front end has come makes our portal tell every value once more; a front end that comes and goes often is told once for all. One check to add for item 1: an app of ours follows a change that was made while there was no front end (fake_portal.py ends and comes back).

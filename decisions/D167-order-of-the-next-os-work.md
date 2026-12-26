---
id: D167
title: "The order of the next OS work: graphics, Flatpak apps, snapshots, the installer, hardening alongside"
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/README.md
---

# D167: The order of the next OS work

The OS work takes on its next large pieces in this order: graphics, so that the desktop's compositor runs on our OS; Flatpak apps installed per user; snapshots of the users' folders; an installer and first-start setup; with hardening that is designed but not built going on alongside. Within graphics, running the desktop's own bare compositor on the image is to come as soon as possible.

**Status:** decided on 2026-12-17 by the owner, in the task board's inbox (task T070).

## The decision

The orchestrator's proposal, as put to the owner:

> "The base system now installs, boots, updates, signs users in and sleeps on a real machine, and testing on the lab desktop no longer holds anything back. The coordinator proposes this order for what the OS work takes on next, each as its own task, two or three at a time: (1) graphics on the lab desktop, so the desktop session's compositor can run on our OS; (2) Flatpak apps installed per user in the user's folder, as the app model specifies; (3) snapshots of the user's folders every 15 minutes, the base of safe agent work and of backup; (4) an installer and first-start setup, replacing today's writing of a disk image; (5) hardening that is designed but not built: the machine area's key tied to our signed boot, the way out of a restart loop, real signing keys when the owner is ready."

The owner chose "As proposed", and added:

> "We also want to test the bare compositor, let's not forget about that. The sooner that works, the sooner we can test our DE."

## The options that were considered

The owner was offered the proposed order; the installer and first-start setup first; snapshots and backup first; or another order. The owner chose the proposed order.

## Why

The orchestrator's reasons for the proposal, which the owner accepted without adding to them, except on the compositor:

- **Graphics first** because the desktop is being built in parallel and cannot be tried on the real OS until the image can put a picture on a screen with acceleration. The owner's addition makes the aim explicit: the desktop's own compositor running bare on the image, soon, because that is what unblocks testing the desktop environment.
- **Flatpak apps next** because every app, ours included, reaches users that way, and the per-user layout (apps inside the user's encrypted folder) is the part no existing system gives us.
- **Snapshots then** because safe agent work and backup both stand on them.
- **The installer after** because writing a disk image is enough for the lab and for testers until the rest is worth installing.
- **Hardening alongside** because each item is small and independent, and some wait on the owner (real signing keys).

## What it costs

An installer comes late, so until then a machine gets the OS by writing a disk image. Snapshots, and with them the first form of safe agent work, wait behind apps.

## Links

- Board tasks: T070 (the question), T069 (graphics), T074 (the desktop's compositor as an image element), T091 (Flatpak apps per user).
- Specs: [03-app-model.md](../specs/03-app-model.md), [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md), [20-backup.md](../specs/20-backup.md), [21-boot-integrity.md](../specs/21-boot-integrity.md).

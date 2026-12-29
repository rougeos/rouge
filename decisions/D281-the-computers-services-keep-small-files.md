---
id: D281
title: Each of the computer's own services keeps small files, and no database
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/04-state-model.md
---

# D281: Each of the computer's own services keeps small files, and no database

The computer's own services are programs that run without a window: sign-in and accounts, networks, Bluetooth, sleep, permissions, updates and a few more. Each keeps what it has to remember in small files and is the only one to change them. A screen shows a copy, and a change is always a request to the service.

**Status:** decided by the owner on 2026-12-29, in task T1868. The services work this way today.

## Context

The desktop draws from one database ([D258](D258-the-desktop-draws-from-one-database.md)), and an app has one of its own ([D259](D259-an-apps-database-is-its-own.md)). It had to be settled whether the services should have one too.

## The options

1. **Small files, as today** (chosen).
2. **A database in every service.** The same tool everywhere, but more code in programs that run with high rights.

## The owner's answer

> Yes to both; What format are these files in? Is it all files that we've designed?

## Why this one

- Each service holds little, and none searches.
- Only accounts has changes that must hold together. One of those is a lock on a person's encrypted folder, which no database covers. It has a safeguard of its own for a power cut.

## The formats

Files of our own design, in JSON:

- **Accounts:** a record for each account, and the counts of wrong passwords.
- **App permissions:** each person's yes or no for each app.
- **System updates:** the last 20 changes, and what was tried last.
- **Installing and updating apps:** jobs that are not finished, and updates that wait.
- **Screen and keyboard light:** the levels.
- **Who saved a network, who paired a device.**

Files of our own design, in a simpler form:

- **Sleep:** lines of `name=value`.
- **Power mode:** one word, forgotten at a restart.
- **App secrets:** 64 random bytes for each app.
- **Crash records:** a folder for each crash, with the kernel's own text.

Not settled yet:

- **How far the first setup got.** The system gives the setup's own program a small folder for it, which is emptied once there is an account. The program is still being built, and the format of its answers is open (T497). One empty file there marks that the recovery key was shown. No password, key or network secret goes in ([os/docs/setup.md](../os/docs/setup.md)).

Files of other projects, in their formats:

- **Networks and their passwords:** NetworkManager's.
- **Paired devices:** BlueZ's.
- **Name, language, keyboard and time zone:** systemd's.
- **Battery history and the charge limit:** UPower's.
- **The sandbox's list,** such as the camera: Flatpak's.
- **The header of an encrypted folder:** LUKS's.
- **Which system version starts, and how often it was tried:** systemd-boot's.

## What it costs, and what follows

- **Each service writes its files safely by itself:** a new file beside the old one, then exchanged, so that a power cut leaves one or the other.
- **Nothing searches across services.** A screen that shows several asks each one.
- **It is looked at again** when a service needs a search or thousands of entries.

## Links

- [Spec 04](../specs/04-state-model.md): what is kept where
- [What the computer's services keep](../os/docs/what-services-keep.md): each service, what it keeps and who may change it
- [D261](D261-a-persons-settings-are-one-readable-file.md): a person's own settings, which are not a service's

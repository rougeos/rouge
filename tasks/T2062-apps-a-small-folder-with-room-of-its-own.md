---
id: T2062
title: Apps: a small folder with room of its own, for where the windows are
status: in-progress
owner: t1632-small-writes
area: os
created: 2026-12-27
updated: 2026-12-27T12:57Z
parent: T1207
---

## Goal

Each app that asks for it gets a small folder whose room stays its own, so that it can still save where its windows are when the account is full.

The owner decided this on 2026-12-27 (T1207): "I'm fine to reserve space, and I really don't think we should optimize anything related to backups/history. It's 1MB, who cares."

T1632 tried the ways to do it. The only fast one that kept writing while another program filled the account was a small database with its space set aside before, in a folder without history and without copy-on-write.

- The base makes that folder for each app and says where it is.
- The framework opens the database in it and sets the space aside (Kit).
- The folder has no history because a snapshot breaks the reserved space. Nothing else is built for backups.

## Done when

- [ ] A short page says the folder's name, who makes it and when, for our own apps and for apps from the store, and what happens on accounts that exist; Kit and Apps have agreed to it
- [ ] On an image: with the account filled to the last byte and another program still filling it, an app saves 200 of 200 small changes, while running and after a new start
- [ ] No snapshot of the account holds the folder, and the other folders of an app are as before
- [ ] Kit and Apps are told when it is on main

## Log

- 2026-12-27T12:56Z started
- 2026-12-27T12:57Z The page for the base's half is written (folder reserved/ in the app's folder, made by the launcher and by Flatpak, named in ROUGE_RESERVED_DIR; the app's state folder stays as it is). Tried on the Linux machine: an ordinary user can mark an empty subvolume no-copy-on-write, what is made in it inherits the mark, and a snapshot of the parent leaves it out. Waiting for the coordinator's word before building.
- 2026-12-27T12:57Z The page stands and is accepted by the coordinator: a folder of its own in each app's folder, made before the app starts, without copy-on-write and without history. The state folder of an app stays as it is.
  - Sent to Kit and Apps; the build starts when Kit agrees to the name and the variable.

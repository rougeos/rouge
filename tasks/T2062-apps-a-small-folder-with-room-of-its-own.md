---
id: T2062
title: Apps: a small folder with room of its own, for where the windows are
status: done
owner: t1632-small-writes
area: os
created: 2026-12-27
updated: 2026-12-27T16:43Z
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

- [x] A short page says the folder's name, who makes it and when, for our own apps and for apps from the store, and what happens on accounts that exist; Kit and Apps have agreed to it
- [x] On an image: with the account filled to the last byte and another program still filling it, an app saves 200 of 200 small changes, while running and after a new start
- [x] No snapshot of the account holds the folder, and the other folders of an app are as before
- [x] Kit and Apps are told when it is on main

## Log

- 2026-12-27T12:56Z started
- 2026-12-27T12:57Z The page for the base's half is written (folder reserved/ in the app's folder, made by the launcher and by Flatpak, named in ROUGE_RESERVED_DIR; the app's state folder stays as it is). Tried on the Linux machine: an ordinary user can mark an empty subvolume no-copy-on-write, what is made in it inherits the mark, and a snapshot of the parent leaves it out. Waiting for the coordinator's word before building.
- 2026-12-27T12:57Z The page stands and is accepted by the coordinator: a folder of its own in each app's folder, made before the app starts, without copy-on-write and without history. The state folder of an app stays as it is.
  - Sent to Kit and Apps; the build starts when Kit agrees to the name and the variable.
- 2026-12-27T13:06Z Kit agrees to the folder's name and the variable; nothing in the plan changes. The build begins, on a branch of its own.
- 2026-12-27T13:15Z Built: base/app-state at dec0ed787 (launcher, patch 0005, tests, docs). Base run 52114003437 is running.
  - It runs every job: the commit message named none.
  - Passed here: the guest test's launcher and full-account parts (27 of 27), on a 7.2.12 kernel with test paths.
  - Cost of a start: median 1.69 ms to Node before, 2.09 ms after (no folders: 1.22).
  - Not run here: the Flatpak and session checks. The run is their first.
- 2026-12-27T13:16Z Built and pushed on base/app-state (dec0ed787); read by the coordinator and accepted, if its full run (52114003437) is green.
  - One way of making the folders for apps of the image and for Flatpaks. An app always starts, also when its folder cannot be made.
  - It costs a start 0.4 ms.
  - The test fills an account to its last byte with another program still filling, checks that an ordinary write is refused, and then asks for 200 of 200 saved changes, while running and after a new start.
- 2026-12-27T14:06Z Base run 52114003437 (dec0ed787, every job): all integrity jobs passed, and accounts but for short-5.
  - G8 passed, the full account included: 200 of 200 while running and after a new start.
  - F3, F5, F12 and DL4 passed (Flatpak's folders and a sub-sandbox's variable).
  - The one failure is part CDE's harness (shrinkDied), which e8e2e594c on main mends; this branch is older than it.
  - A program opened by Files gets no ROUGE_RESERVED_DIR.
- 2026-12-27T15:46Z blocked: Built, read and green on its own branch. It is in the twelfth joint branch (run 52128091572), whose landing is the coordinator's.
- 2026-12-27T16:27Z On `main` with the twelfth joint branch.
- 2026-12-27T16:43Z checked: A short page says the folder's name, who makes it and when, for our own apps and for apps from the store, and what happens on accounts that exist; Kit and Apps have agreed to it
- 2026-12-27T16:43Z checked: On an image: with the account filled to the last byte and another program still filling it, an app saves 200 of 200 small changes, while running and after a new start
- 2026-12-27T16:43Z checked: No snapshot of the account holds the folder, and the other folders of an app are as before
- 2026-12-27T16:43Z checked: Kit and Apps are told when it is on main
- 2026-12-27T16:43Z done

## Result

On `main` with the twelfth joint branch (fc0859799), whose full run was green.

Each app that asks gets `reserved/` in its own folder, named in `ROUGE_RESERVED_DIR`: no history, no copy-on-write, made before the app starts.

On the image, with the account filled to its last byte and another program still filling it, 200 of 200 small changes are saved, while the app runs and after a new start.

Kit and Apps are told. The framework's half is T2063.

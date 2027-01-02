---
id: D415
title: The Trash stands beside a person's files, not inside them
status: superseded
date: 2026-12-24
decided_by: orchestrator
supersedes: []
superseded_by: [D577]
refined_by: []
refines: [D516]
specs:
  - specs/26-account-service.md
  - specs/16-files-app.md
---

# D415: The Trash stands beside a person's files, not inside them

> **Superseded on 2026-12-31 by [D577](D577-home-holds-files-apps-config-and-trash.md):** the Trash still stands beside the files, but in a place that the person sees, `~/trash`, and the hidden second place goes.

A person's files and their Trash are two folders side by side on one encrypted volume. `~/user`, the folder that apps can be given, shows only the first. So no rule has to hide the Trash from an app: it is not in anything the app was given.

**Status:** decided on 2026-12-24 by the coordinator of the base system, to carry out the owner's [D516](D516-private-home-trash.md). It comes in two versions of the system. The first opens both the old and the new arrangement and changes no account. The second (2026-12-30) makes new accounts this way and moves the others.

## Context

The owner decided that a sandboxed app with general access to a person's files must not see what they discarded, nor where it came from.

Until now `~/user` was the volume itself. The usual place for a Trash on Linux is a folder at the top of the volume, which every app with access to the files would then see. On our image a move to the Trash did not work at all.

A move to the Trash should take no time, however large the item is. That is a rename, and Linux allows a rename only inside one mounted volume.

## Options

1. **A hidden folder in `~/user`, covered for each sandboxed app.** Tried first (board task T724). It needs a change of ours to Flatpak, and an app that writes to the covered place is told that it worked while the data is lost. Each new way of giving an app access has to remember the rule.
2. **A Trash on another volume.** Every move there copies the whole item and deletes the first one. A large folder takes minutes, and a cut in the middle leaves two halves.
3. **The two side by side on the person's volume** (chosen). `~/user` shows one of them. The whole volume is mounted a second time at a place that only the person's own programs reach.

## Why this one

- It keeps the Trash private because of where it is. Nothing has to be remembered for each app or each new permission.
- A move is one rename. In a trial 300 MB took under 0.1 ms.
- It needs no change to Flatpak.

## How it is built

- The volume holds `files`, which `~/user` shows, and `trash`, with the usual two folders `files` and `info`. A mark on the volume, which only the system can write, says which arrangement it has.
- The second mount is at `/home/.volume/<number of the account>`. It is under `/home` because system services that may not see people's files are usually kept out of `/home` as a whole; anywhere else they would have needed a rule of their own. An outside review of the first version, which had it elsewhere, found this.
- If that mount cannot be made, the sign-in goes on without a Trash. An app must say that there is none, and never make a substitute in the person's files.

## Why two versions

The system can go back to its previous version ([D185](D185-after-going-back-the-version-left-is-set-aside.md)). That version has to be able to open what the newer one made. So the version that only reads the new arrangement comes first, and accounts are moved when the version before is one that can read it.

## How an old account is moved

At a sign-in, before anything can see the folder, the system prepares a second copy of the volume that shares the data with the first (a snapshot), arranges that copy, and exchanges the two in one step. So a power cut leaves the account wholly old or wholly new, and the time does not grow with the number or size of files. Renaming everything in place was not taken: a cut or a full disk in the middle would leave half an account. When the move cannot be made, the person signs in as before, without a Trash, and it is tried again.

## Consequences accepted

- The person's volume is mounted twice while they are signed in, and a sign-out has one more thing to take away.
- An app that is given all of `/home` reaches the Trash, as it reaches every home. The default rules give this to no app.
- A desktop toolkit's own "move to trash" does not find this Trash. A sandboxed app's request to discard a file still fails, as before; serving it is approved ([D451](D451-the-list-of-what-a-sandboxed-app-may-reach.md)) and not built.
- When an account is moved, its files keep their contents, names and dates of change and access, but not the numbers by which programs recognize them. A program that remembered a file by its number may ask for it again.
- Other volumes, such as a USB disk, have no Trash yet.

## Links

- The account's volume: [specs/26-account-service.md](../specs/26-account-service.md), section 2. What Files does with it: [specs/16-files-app.md](../specs/16-files-app.md), "Trash and restore".
- Board task T783.

---
id: D577
title: A person's Home holds four folders, files, apps, config and trash, and cannot be changed itself
status: decided
date: 2026-12-31
decided_by: owner
supersedes: [D415]
superseded_by: []
refined_by: []
refines: [D025, D516]
specs:
  - specs/26-account-service.md
  - specs/04-state-model.md
  - specs/16-files-app.md
---

# D577: Home holds files, apps, config and trash, and cannot be changed itself

The folder at the top of an account, `/home/<name>`, is called Home. It holds four folders that a person can see: `files`, `apps`, `config` and `trash`. Nobody can add, rename or remove anything beside them. The person's own files, until now in `~/user`, are in `~/files`, and the folder is called Files on the screen.

**Status:** decided on 2026-12-31 by the owner. Not built yet: it comes in one version of the system for the account service, the desktop and the apps together.

## Context

Since [D25](D025-three-folders.md) an account has had three folders: `user` for the person's files, `apps` for what apps keep, and `config`. On the screen the first was called Home, though it was not the top.

Since [D415](D415-the-trash-beside-the-files.md) the Trash has stood beside the person's files and not inside them, so that no app that is given the files sees what was thrown away. It was reached through a second, hidden place, `/home/.volume/<number>`, because a move to the Trash takes no time only inside one mounted volume.

So a person could not see where their Trash is, and "Home" named something that was not the top of anything.

## What the owner decided

In the owner's words: "And let's call it files. Both the folder and in the UI. This way you have Apps and Files. Which makes sense. And Home is in the go menu, it's one level up and is the root of what the user can see. That also can't write anything in home, nor delete/rename anything."

And: "no need for complex migration scripts. We can just reset" the two computers that run the system today.

## Options for the Trash's place

1. **All in one mounted volume, at Home itself (chosen).** `files` and `trash` are plain folders side by side. A move between them is one rename, and every program uses the same visible path.
2. **Each folder mounted on its own, as before.** A rename from one mount to another is refused by Linux, even on the same disk, so the hidden second place would have to stay.
3. **The Trash inside `files`.** Every app that is given the files would see it, which [D516](D516-private-home-trash.md) rules out.

## How Home is kept as it is

Until now Home was mounted read-only. With one mount that would make the files read-only too. Instead Home and the Trash's own folder belong to the system and carry the attribute that forbids any change of what stands in them, also by the system's own programs. Tried in a Linux machine the same day: neither the person nor an administrator's command could create, rename or remove anything there.

A sandboxed app is given `~/files` or a folder in it, and its own folder in `~/apps`. Home, `~/config`, `~/apps` as a whole and `~/trash` are refused to every app, whatever it asks for and whatever is chosen in a dialog.

## Consequences accepted

- An account made before is not moved. The new version does not open it and does not touch it: the sign-in says that an earlier version made it. The two computers in use are set up anew.
- The version before cannot open an account made by the new one. Going back over this change leaves such an account closed until the system goes forward again.
- From `~/files` to `~/apps` or `~/config` a move is a copy, as before: these two stay volumes of their own.
- The system, the desktop and the apps change in one step, since none of them works without the others.

## Links

- The account's volume: [specs/26-account-service.md](../specs/26-account-service.md), section 2, which changes with the version that brings this.
- Board tasks T2983, T2984 and T2985.

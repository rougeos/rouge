---
id: D169
title: Great, bulletproof SMB support built into the OS
status: decided
date: 2026-12-17
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: []
specs:
  - specs/00-vision.md
---

# D169: Great, bulletproof SMB support built into the OS

Rouge has SMB support built in that is good enough for professionals to work directly on shared storage, such as editing a film from a NAS, and that does not break.

**Status:** decided on 2026-12-17 by the owner, as part of the vision. Not designed or built ([Q164](../specs/open-questions.md)).

## The decision, in the owner's words

> "Part of the vision: great builtin SMB support. Existing linux solutions aren't amazing. SMB is essential for professionals to work on shared storage, like movie editing directly from a NAS and other such workflows. We will need something great and bulletproof there."

## Why

The owner's reasons, as given: SMB is essential for professionals who work on shared storage; editing video directly from a NAS is the example; and what Linux offers today is not good enough.

## Where the image stands

Checked on the lab desktop on 2026-12-17. The kernel's SMB client is built as a module (version 2.61, with DFS, Kerberos upcalls and the local cache enabled). Nothing else is present: no mount helper, no user-space SMB library, no way for a user to find a share, sign in to it or mount it.

## Options considered

None were compared; the owner stated the goal. The choices the design will have to make are in Q164.

## What it costs, and what is not known

The orchestrator's observations, none decided.

- **What "not amazing" on Linux usually means,** in the orchestrator's reading and not the owner's words: there are two ways to reach a share. One goes through the kernel's client: the share is a real file system that every app can open, and it is fast, but mounting it needs root and a command line, and a server that goes away can leave apps frozen on a dead mount. The other goes through a user-space library inside the desktop's file layer: it is easy to browse and sign in, but only apps written for that layer see the files, other apps get a slow bridge, and large files and random access suffer. Neither is what a video editor needs.
- **The likely shape:** the kernel's client for the data, because professional apps need ordinary files at full speed; and a service of the OS that mounts on the user's behalf, with no terminal and no root, holds the credentials per user, and takes care of what happens when the network or the server changes. Discovery and sign-in are part of the Files app.
- **Sandboxed apps.** Apps on Rouge are Flatpaks, and a sandboxed app usually reaches files it was not given through a bridge that copies data through user space. A video editor reading tens of gigabytes from a share cannot go through that. How a share is granted to an app at a real path, at full speed, belongs with the app model ([D021](D021-flatpak.md)).
- **"Bulletproof" has to be a list of failures that are tested:** the server restarts; the cable is pulled and put back; the laptop sleeps and wakes, or moves from Ethernet to Wi-Fi; the link is slow or lossy; the share fills up; the password changes. In each, apps must not freeze, a write that was acknowledged must not be lost, and the share comes back by itself. Sleep is already the thing the project does not compromise on ([D119](D119-sleep-and-power.md)); network file systems are a classic cause of failed sleeps.
- **"Great" has to be measured,** against macOS on the same NAS and network: sustained read and write on 1, 2.5 and 10 Gb links (which needs the multichannel and large-read features of SMB 3 to be on and working), many small files, and moving around inside a large video file.
- **Not said by the owner, to ask:** whether Rouge also serves shares to other machines (the kernel has a server too), sign-in to company networks (Kerberos, Active Directory), and whether backup to a share ([20-backup.md](../specs/20-backup.md)) rides on the same mount.
- **Where fixes go.** Problems found in the kernel's client are fixed upstream or carried as small patches on their way upstream, as for power ([D135](D135-sleep-choices.md)); the kernel is our own element.

## Links

- The vision: [specs/00-vision.md](../specs/00-vision.md).
- Open design: tracker Q164; board task T104.

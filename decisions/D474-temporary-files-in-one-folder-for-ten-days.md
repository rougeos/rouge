---
id: D474
title: An app's temporary files are in one folder, until a restart or for ten days
status: decided
date: 2026-12-29
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D513]
specs:
  - specs/03-app-model.md
---

# D474: An app's temporary files are in one folder, until a restart or for ten days

An app has one folder for its temporary files, `~/apps/<id>/tmp`, on disk. What a sandboxed app writes to `/tmp` goes there too. The folder is emptied at the first sign-in after a restart, and a file that nothing has touched for 10 days is deleted. Closing the app, a crash, or signing out and in again deletes nothing.

**Status:** decided on 2026-12-29 by the owner (task T2546). It refines [D513](D513-app-data-cache-and-temporary-folders.md), which gave each app the folder and left open how temporary storage is made. Built and on `main` since the same day; shown on an image over a close, a crash, a sign-out and a restart (test F12).

## Context

Apps write temporary files while they work: a half-finished export, part of a download, the undo steps of a large picture. Until now an app from a store had two places for them and picked one without saying so.

- **`~/apps/<id>/tmp`**, for an app that asks the system for a temporary folder. It was emptied at every sign-in, and after 30 days without use.
- **`/tmp`**, for an app that writes to that fixed path. Flatpak gives each app a private one in memory. It is gone when the app closes, and small: about 3 GB on a computer with 32 GB of memory, shared by all open apps.

The owner asked whether deleting an app's temporary files at every close is stricter than other systems are, and what the others do.

## What other systems do

As we found it in December 2026. None deletes at a sign-in.

- **macOS:** the files stay when an app closes. They go at a restart, and after 3 days without use. The 3 days stand in the system's own cleaning job. In 2024 an Apple engineer wrote that the folders of sandboxed apps do not seem to be emptied by the system at all.
- **Fedora, Arch, Debian 13:** `/tmp` is in memory, so a restart empties it. systemd's usual rule deletes there what nobody used for 10 days. `/var/tmp`, on disk, survives a restart and has 30 days.
- **Flatpak apps on any of these:** `/tmp` is private, in memory and gone when the app closes. We found no rule that empties their folder on disk.
- **Windows:** the files stay, and by default are cleaned up when the disk gets full.

## The options

1. **One folder on disk, emptied after a restart or after some days without use** (chosen).
2. **One folder on disk, emptied at every sign-in.** Less stays behind. But signing out for a moment would lose what an app had kept.
3. **Two places, as it was.** Nothing to build. But work that needs more room than there is memory fails, and a crash loses it.

## Why

- One rule instead of two, close to what a person knows from other systems.
- A large file fits, and after a crash an app can find its work again. Whether it does is up to the app.
- **Ten days** is the owner's number: "if macOS does 3 days, we can get away with shorter than 30 days. Maybe 10 days?" It is also what systemd uses for `/tmp`.
- **At a sign-in, not at the restart itself,** because a person's folder is encrypted. Nothing in it can be deleted before they have signed in.

## Costs and consequences accepted

- What an app forgets takes room on the disk until the next restart, or for ten days on a computer that only sleeps. Private things among it, such as a picture that was open, stay as long. They are in the person's encrypted folder, and no other sandboxed app sees them.
- We carry one more change to Flatpak.
- An app that leans on `/tmp` being empty when it starts finds its old files there. How the ones that break on that are helped is part of the work.
- As before, temporary files are in no backup and not in the file history (D513).

## Not decided here

Programs that are not apps, and the system's own `/tmp`, stay as they are.

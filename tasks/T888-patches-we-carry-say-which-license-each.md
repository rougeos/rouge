---
id: T888
title: Patches we carry: say which license each one is under
status: queued
owner: os-coordinator
area: os
created: 2026-12-23
updated: 2026-12-23T15:26Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Say, beside each patch we carry on someone else's source, which license that patch is under.

The repository is MIT (D122). Its patch files change other projects' code, so they stay under those projects' licenses. Six of them change Flatpak, which is under the LGPL 2.1 or later. No file says so today.

The next case is the helper for X11 apps (T346), whose project is under the MPL 2.0.

## Choice

How do we keep our patches to projects under the LGPL or the MPL?

You decided that changes to other projects are kept here as patch files, as long as we note them. One point was never put to you: such a patch stays under that project's own license, while this repository says MIT.

- Today it concerns six patches to Flatpak (LGPL 2.1 or later). They are already here, with no notice, which is my oversight.
- Next would be the helper that lets X11 apps run (MPL 2.0).
- Neither license reaches our own code. Both ask that our changes to their files stay open, which they are.

I recommend the first: nothing moves, and each folder says plainly what is not MIT.

1. Keep them here, with a notice in each folder naming the project and its license (Recommended)
2. Move them to forks of our own, as for the Mac's kernel, so that this repository is MIT only
3. Keep Flatpak's here with a notice, and ask me again for each new project

## Done when

- [ ] The owner has said how patches of projects under the LGPL or the MPL are kept
- [ ] Every folder with patches has a notice with the project, its license and what we changed
- [ ] The decision record says what it refines in D122, and AGENTS.md no longer says less than it

## Log

- 2026-12-23T15:26Z asked: How do we keep our patches to projects under the LGPL or the MPL? You decided that changes to other projects are kept here as patch files, as long as we note them. One point was never put to you: such a patch stays under that project's own license, while this repository says MIT. - Today it concerns six patches to Flatpak (LGPL 2.1 or later). They are already here, with no notice, which is my oversight. - Next would be the helper that lets X11 apps run (MPL 2.0). - Neither license reaches our own code. Both ask that our changes to their files stay open, which they are. I recommend the first: nothing moves, and each folder says plainly what is not MIT. (1: Keep them here, with a notice in each folder naming the project and its license (Recommended); 2: Move them to forks of our own, as for the Mac's kernel, so that this repository is MIT only; 3: Keep Flatpak's here with a notice, and ask me again for each new project)

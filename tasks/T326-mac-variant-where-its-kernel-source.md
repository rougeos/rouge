---
id: T326
title: Mac variant: where its kernel source comes from
status: queued
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-21T10:29Z
blocked: waiting for the owner's answer
waiting: the owner
---

## Goal

Where the Mac variant's kernel source comes from, after the owner's rule that the build depends on other repositories as little as possible (D193: 'We can vendor these changes if possible').

Measured by the Mac work's coordinator on 2026-12-21, and the repository checked by me:
- the Mac variant's kernel is not the upstream kernel plus a few patches. Its base is a public kernel tree of a third-party project for Apple Silicon (an organization with many contributors; our account can only read it), based on Linux 7.3
- that tree differs from upstream 7.3 by 3,343 files and 1.44 million added lines when cut down to the kernel and its device trees: a difference of 55 MB as text, 8.6 MB compressed, from more than 12,000 commits
- our own patches on top of that tree are small: about 1 MiB

So the difference is too large to carry as patch files that a person can read and refresh one by one. Our own 1 MiB is vendored here either way.

## Choice

The Mac kernel's base cannot be vendored as patches: it is a third-party Apple Silicon kernel tree that differs from the upstream kernel by 55 MB of changes (3,343 files, over 12,000 commits). Our own patches on top are about 1 MiB and come here either way. 'If possible' was yours, so how should the build get that base?

(1) Our own snapshot. An archive of that tree at one commit, made once, its checksum pinned in the build, stored with this repository's release files (a kernel source archive is some 150 MB; not measured yet). The build fetches nothing from that project. A refresh makes a new archive, as a task.

(2) Pin their public repository by commit. The simplest, and how the upstream kernel is taken for our own kernel. The build then depends on that repository staying reachable and keeping that commit.

(3) The whole difference as one compressed patch file in this repository. Nothing outside at all, but 8.6 to 11.9 MB of unreadable file added to the history at every refresh, for good.

1. Our own snapshot of the tree
2. Pin their repository by commit
3. One compressed patch file here

Lean: 1

## Done when

- [ ] The owner's choice recorded in D193 The Mac work's coordinator has it in writing, with where the patches live in the build

## Log

- 2026-12-21T10:29Z asked: The Mac kernel's base cannot be vendored as patches: it is a third-party Apple Silicon kernel tree that differs from the upstream kernel by 55 MB of changes (3,343 files, over 12,000 commits). Our own patches on top are about 1 MiB and come here either way. 'If possible' was yours, so how should the build get that base? (1) Our own snapshot. An archive of that tree at one commit, made once, its checksum pinned in the build, stored with this repository's release files (a kernel source archive is some 150 MB; not measured yet). The build fetches nothing from that project. A refresh makes a new archive, as a task. (2) Pin their public repository by commit. The simplest, and how the upstream kernel is taken for our own kernel. The build then depends on that repository staying reachable and keeping that commit. (3) The whole difference as one compressed patch file in this repository. Nothing outside at all, but 8.6 to 11.9 MB of unreadable file added to the history at every refresh, for good. (1: Our own snapshot of the tree; 2: Pin their repository by commit; 3: One compressed patch file here)
- 2026-12-21T10:29Z Coordinator: asked the owner (three ways, lean on our own snapshot). Told the Mac work's coordinator: the element's source waits for this answer; the patches' folder and its reading before the first push do not; the element takes this repository at a pinned commit, as the compositor's does, so the cache names need no new line

---
id: T326
title: Mac variant: where its kernel source comes from
status: done
owner: coordinator
area: os
created: 2026-12-21
updated: 2026-12-30T03:17Z
---

## Goal

Where the Mac variant's kernel source comes from, after the owner's rule that the build depends on other repositories as little as possible (D193: 'We can vendor these changes if possible').

Measured by the Mac work's coordinator on 2026-12-21, and the repository checked by me:
- the Mac variant's kernel is not the upstream kernel plus a few patches. Its base is a public kernel tree of a third-party project for Apple Silicon (an organization with many contributors; our account can only read it), based on Linux 7.3
- that tree differs from upstream 7.3 by 3,343 files and 1.44 million added lines when cut down to the kernel and its device trees: a difference of 55 MB as text, 8.6 MB compressed, from more than 12,000 commits
- our own patches on top of that tree are small: about 1 MiB

So the difference is too large to carry as patch files that a person can read and refresh one by one. Our own 1 MiB is vendored here either way.

## Choice

The Mac kernel's base cannot be vendored as patches: it is a third-party Apple Silicon kernel tree that differs from the upstream kernel by 55 MB of changes (3,343 files, over 12,000 commits). Our own patches on top are about 1 MiB. 'If possible' was yours, so how should the build get that base?

The Mac work's coordinator says you raised a further way in its session: a kernel repository of our own, a fork of that tree, with our patches there, rebased from time to time. I did not read your words myself, and it changes two things you told me today, so I ask before recording it. It is the first option below, and my lean.

(1) Our own fork, a new public repository in our organization (the Mac side proposes the name linux-apple). The build pins it by commit, as it pins our renderer fork. Our 1 MiB of patches lives there as commits, not in this repository.
What it changes: your answer on T302 that the patches move here into a GPL folder is replaced, and this repository stays MIT only. 'No other repos in the build' is read as: none that is not ours.
What it needs: your go-ahead to create that public repository. Everything pushed there is public, so the rule on private notes covers its commits and their messages, and I have them read before the first push.

(2) Our own snapshot: an archive of that tree at one commit, its checksum pinned, kept with this repository's release files (some 150 MB, not measured); our patches in the GPL folder here.

(3) Pin the third party's repository by commit; our patches in the GPL folder here. The build then depends on that repository staying reachable.

(4) The whole difference as one compressed patch file here: 8.6 to 11.9 MB of unreadable file added to the history at every refresh.

1. Our own fork, patches there
2. Our own snapshot, patches here
3. Pin their repository, patches here
4. One compressed patch here

Lean: 1

## Answer

- 2026-12-21T10:34Z option 1: Our own fork, patches there

## Done when

- [x] The owner's choice recorded in D193 The Mac work's coordinator has it in writing, with where the patches live in the build

## Log

- 2026-12-21T10:29Z asked: The Mac kernel's base cannot be vendored as patches: it is a third-party Apple Silicon kernel tree that differs from the upstream kernel by 55 MB of changes (3,343 files, over 12,000 commits). Our own patches on top are about 1 MiB and come here either way. 'If possible' was yours, so how should the build get that base? (1) Our own snapshot. An archive of that tree at one commit, made once, its checksum pinned in the build, stored with this repository's release files (a kernel source archive is some 150 MB; not measured yet). The build fetches nothing from that project. A refresh makes a new archive, as a task. (2) Pin their public repository by commit. The simplest, and how the upstream kernel is taken for our own kernel. The build then depends on that repository staying reachable and keeping that commit. (3) The whole difference as one compressed patch file in this repository. Nothing outside at all, but 8.6 to 11.9 MB of unreadable file added to the history at every refresh, for good. (1: Our own snapshot of the tree; 2: Pin their repository by commit; 3: One compressed patch file here)
- 2026-12-21T10:29Z Coordinator: asked the owner (three ways, lean on our own snapshot). Told the Mac work's coordinator: the element's source waits for this answer; the patches' folder and its reading before the first push do not; the element takes this repository at a pinned commit, as the compositor's does, so the cache names need no new line
- 2026-12-21T10:32Z Coordinator: the Mac work's coordinator relays that the owner, in its session, asked 'Could it make sense to have a dedicated kernel repo that's a fork of [the third-party tree] and have our patches there instead of in the main repo?' and added 'That way we rebase from time to time.' I did not read these myself, and they would change two things the owner told me directly today (the patches in a GPL folder here, T302; no other repository in the build). So nothing is recorded as decided: the fork is added to the question as a fourth way, and it is now my lean
- 2026-12-21T10:32Z reworded: The Mac kernel's base cannot be vendored as patches: it is a third-party Apple Silicon kernel tree that differs from the upstream kernel by 55 MB of changes (3,343 files, over 12,000 commits). Our own patches on top are about 1 MiB. 'If possible' was yours, so how should the build get that base? The Mac work's coordinator says you raised a further way in its session: a kernel repository of our own, a fork of that tree, with our patches there, rebased from time to time. I did not read your words myself, and it changes two things you told me today, so I ask before recording it. It is the first option below, and my lean. (1) Our own fork, a new public repository in our organization (the Mac side proposes the name linux-apple). The build pins it by commit, as it pins our renderer fork. Our 1 MiB of patches lives there as commits, not in this repository. What it changes: your answer on T302 that the patches move here into a GPL folder is replaced, and this repository stays MIT only. 'No other repos in the build' is read as: none that is not ours. What it needs: your go-ahead to create that public repository. Everything pushed there is public, so the rule on private notes covers its commits and their messages, and I have them read before the first push. (2) Our own snapshot: an archive of that tree at one commit, its checksum pinned, kept with this repository's release files (some 150 MB, not measured); our patches in the GPL folder here. (3) Pin the third party's repository by commit; our patches in the GPL folder here. The build then depends on that repository staying reachable. (4) The whole difference as one compressed patch file here: 8.6 to 11.9 MB of unreadable file added to the history at every refresh. (1: Our own fork, patches there; 2: Our own snapshot, patches here; 3: Pin their repository, patches here; 4: One compressed patch here)
- 2026-12-21T10:34Z answered: option 1 (Our own fork, patches there)
- 2026-12-21T10:34Z Coordinator: the owner's answer read in this file: option 1, our own fork, with the patches there. It replaces the first answer of T302 (no GPL folder in this repository) and is the go-ahead to create the public repository. Being recorded as D195; the Mac work's coordinator told
- 2026-12-21T10:35Z started
- 2026-12-21T10:37Z checked: The owner's choice recorded in D193 The Mac work's coordinator has it in writing, with where the patches live in the build
- 2026-12-21T10:37Z Coordinator: recorded as D195 (refines D193 and D122), with the working rules, spec 28 and the tracker; the Mac work's coordinator has it in writing (the fork by a pinned commit with a tag on each pinned commit, the element in os/elements/variants/apple/, the reading before the first push)
- 2026-12-21T10:37Z done
- 2026-12-29T15:25Z Noted os-coordinator #18682 (T2334): add CONFIG_INET_DIAG=m (with INET_TCP_DIAG following, INET_DIAG_DESTROY off) to the Apple Silicon kernel defconfig on the next kernel move (needed from image 30 onward).
- 2026-12-30T03:17Z mac/kernel-rev10-ane (06851f4905, rouge-apple-7.4.0-rev10) passed Apple variant-only CI run 52656798276 (93.6 min) including CONFIG_INET_DIAG=m / CONFIG_INET_TCP_DIAG=m (#18682) and blacklisted M1 ane.ko (T2621). Handed to os-coordinator for D186 merge.

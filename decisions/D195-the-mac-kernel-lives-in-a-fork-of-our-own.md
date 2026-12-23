---
id: D195
title: The Mac variant's kernel lives in a fork of our own, with our patches as commits there; this repository stays MIT only
status: decided
date: 2026-12-21
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D405]
refines: [D193, D122]
specs:
  - specs/28-hardware-profiles.md
---

# D195: The Mac variant's kernel lives in a fork of our own

The kernel of the Mac variant is built from a public repository of our own organization, a fork of the third-party kernel tree for Apple Silicon that the Mac work builds on, with our patches as commits on top. The build pins it by commit. Our kernel patches do not come into this repository, which therefore stays under the MIT licence alone. This replaces the first part of [D193](D193-the-mac-work-lives-in-this-repository.md), decided earlier the same day.

**Status:** decided, 2026-12-21. **Decided by:** the owner, answering task T326 on the board.

## The decision, in the owner's words

The question put on the board listed four ways for the build to get the Mac kernel's base. The owner chose the first:

> "Our own fork, patches there"

The option's text, which the answer accepts, read: a new public repository in our organization; the build pins it by commit, as it pins our fork of the renderer; our patches live there as commits, not in this repository; the answer of T302 that the patches move here into a GPL folder is replaced; "no other repos in the build" is read as: none that is not ours; and the answer is the go-ahead to create that public repository.

The way itself came from the owner, in the session of the Mac work's coordinator, which relayed it: "Could it make sense to have a dedicated kernel repo that's a fork of [the third-party tree] and have our patches there instead of in the main repo?", and "That way we rebase from time to time." The base system's coordinator did not read those two sentences itself; it put the way to the owner on the board, and the answer above is what is recorded.

## Context

D193 had decided that the Mac work's kernel patches come into this repository, in a folder under the GPL. The same day the owner added a rule: "As much as possible, I'd rather not depend on other repos for our build. We can vendor these changes if possible." The base system's coordinator read both as: the variant's kernel is the upstream kernel release plus patch files kept here.

The Mac work's coordinator then measured what that would mean. The Mac variant's kernel is not the upstream kernel with a few patches. Its base is a public kernel tree of a third-party project for Apple Silicon (an organization with many contributors, which we can only read), based on Linux 7.3:

- that tree differs from upstream 7.3 by 3,343 files and 1.44 million added lines when cut down to the kernel and its device trees: 55 MB as a text difference (8.6 MB compressed), from more than 12,000 commits;
- our own patches on top of that tree are about 1 MiB;
- the tree was being pushed to within minutes of the measurement: it moves fast.

"If possible" was the owner's condition, and at that size it is not: a difference of 55 MB cannot be kept as patch files that a person reads and refreshes one by one.

## Options considered

- **A fork of our own, with our patches there.** The difference stays what it is upstream, git history; our patches are commits on top; a refresh is a rebase. The build depends on one more repository, but it is ours, as the renderer's fork is. Our patches being GPL, they are then in a GPL repository and not in this one. Chosen.
- **A snapshot of our own.** An archive of the third-party tree at one commit, its checksum pinned, kept with this repository's release files, and our patches in the GPL folder here. The build fetches nothing from the third party. A refresh makes a new archive of about 150 MB (not measured). This was the base system's coordinator's first lean, before the fork was raised.
- **Pin the third party's repository by commit**, with our patches in the GPL folder here. The simplest. The build then depends on a repository we do not control staying reachable and keeping that commit.
- **The whole difference as one compressed patch file here.** Nothing outside at all, at the cost of 8.6 to 11.9 MB of unreadable file added to this repository's history at every refresh.

## Why

The owner's answer gave no reason beyond the choice, and the relayed remark: "That way we rebase from time to time."

The reasons of the base system's coordinator for leaning the same way, which the owner did not state as theirs: a difference of that size belongs in git history and nowhere else; a rebase is the natural form of the refresh the owner asked for; and the GPL then stays out of this repository entirely, which is simpler than one folder with its own licence.

## What it means in practice

- **The repository.** A public repository in our organization (the Mac side's name for it: `rougeos/linux-apple`), a fork of the third-party tree. Creating it is covered by the owner's answer. It is GPL, as the kernel is.
- **The build.** The variant's kernel element (`os/elements/variants/apple/kernel.bst`) takes the fork at a pinned commit. A commit that an element has pinned must stay reachable after a rebase, so each one carries a tag in the fork.
- **No GPL folder here.** `hardware/apple/kernel/` is not created. Everything else of the Mac work that D193 moves here (`hardware/apple/`) is MIT, and the Mac work's coordinator has stated that all of it is the project's own work.
- **The refresh.** The fork is rebased on the third-party tree from time to time, each time as a task on the board, in the Mac work's area.
- **The private notes rule covers the fork.** D193's third part is unchanged: notes on how Apple's hardware interfaces behave, and the observations behind them, are in no public repository. The fork is public, so its commits and their messages are read for that rule before their first push, by a reader that did not write them.
- **The owner's rule on other repositories stands**, read as the answer says: the build takes no input from a repository that is not ours where that can be avoided, and changes we carry are vendored as patch files where their size allows it; where it does not, they live in a fork of ours.

## What it costs

- A second repository of ours among the build's inputs, with a pin to move in step: a change that needs both the kernel and the image is two commits in two places, which D193's GPL folder would have made one.
- The fork must be kept current, or the Mac variant falls behind a tree that moves daily.
- What the third-party tree contains is theirs: we carry it whole and have not read it.
- If the third-party project disappeared, the fork would still hold its history at our last rebase, which is the point of having it.

## What it changes in earlier decisions

- [D193](D193-the-mac-work-lives-in-this-repository.md): its first part (the patches here, in a folder under the GPL) is replaced; its second and third parts (the folder `hardware/apple/`, the private notes) stand. Its added section on vendoring stands as a rule, and its application to the Mac kernel is replaced by this record.
- [D122](D122-mit-license.md): the repository is MIT with no exception again.

## Links

- The measurements and the question: task T326. The Mac work's plan for its first landing: task T324; the fork's refresh: task T328.
- Hardware variants: [specs/28-hardware-profiles.md](../specs/28-hardware-profiles.md)

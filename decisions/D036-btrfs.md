---
id: D36
title: The filesystem is btrfs
status: decided
date: 2026-12-10
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
specs:
  - specs/04-state-model.md
  - specs/09-agent-safety-snapshots.md
---

# D36: The filesystem is btrfs

The filesystem is btrfs, both for the installed system's disk and inside each user's encrypted folder, so that copy-on-write and snapshots are available.

**Status:** decided on 2026-12-10 by the owner.

## Context

Terms used here:

- **Copy-on-write:** the filesystem never overwrites data in place, so a copy of a file or folder can share all its data with the original until one of them changes. Copies are instant and cost no space at first.
- **Snapshot:** a frozen, read-only copy of a folder made this way. It costs almost nothing to create and, afterwards, only the space of what has changed since.
- **Subvolume:** a btrfs folder that can be snapshotted on its own.

The state model puts each user's `apps`, `config` and `user` in one encrypted image ([D25](D025-three-folders.md), [D28](D028-verified-os-encrypted-users.md)), and the safety model for agents and apps needs undo ([D26](D026-apps-read-write-user-files.md), [D37](D037-safe-agent-work.md)).

## Options considered

No alternatives were written up. The owner named btrfs and its reason.

## Why

The owner: "we'll use btrfs for fs", "so that we can enable copy on write and snapshotting". Copy-on-write gives cheap copies, and snapshots give undo points for a user's files.

## Costs and accepted consequences

- **Pitfalls to design around** ([09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 1.3): btrfs's per-snapshot space accounting (quota groups) slows snapshots badly, so it is not used; files rewritten in place, such as databases and virtual machine images, fragment under frequent snapshots; defragmenting breaks shared data and must not run automatically.
- **Encryption sits under btrfs, not inside it.** btrfs's own per-file encryption is not in the mainline kernel, so each user's folder is a LUKS2 image with btrfs inside, stored as a file on the btrfs partition. That stacks copy-on-write twice unless the image file is marked not to use it; its speed is to be measured.
- With every folder a subvolume, snapshots, resets and per-folder exclusions act on one subvolume at a time.

## Supersedes and superseded by

Nothing. Snapshots and undo build on it ([D37](D037-safe-agent-work.md) to [D39](D039-history-covers-everything.md)), as does the backup design ([D100](D100-off-machine-backup.md)) and the disk layout ([D101](D101-disk-layout.md)).

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) sections 1.1 and 1.3.
- [09-agent-safety-snapshots.md](../specs/09-agent-safety-snapshots.md) section 1: what snapshots cost on btrfs.

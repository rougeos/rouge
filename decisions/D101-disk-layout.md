---
id: D101
title: "Disk layout: an EFI partition plus one btrfs partition"
status: decided
date: 2026-12-10
decided_by: owner on the orchestrator's proposal
supersedes: []
superseded_by: []
refined_by: [D426]
specs:
  - specs/08-base-build.md
  - specs/04-state-model.md
---

# D101: Disk layout: an EFI partition plus one btrfs partition

The disk has two partitions: the EFI system partition, which the firmware requires and which holds the bootloader and the signed kernels (so there is no separate `/boot`), and one btrfs partition for everything else. The OS, the users' encrypted folders and the machine's shared config are subvolumes of that one partition, so free space is shared.

**Status:** decided on 2026-12-10 by the owner, on the orchestrator's proposal. A build test has since confirmed installing and booting with this layout on x86_64, with the OS in its own subvolume and a sibling subvolume left untouched ([08-base-build.md](../specs/08-base-build.md)). That an OS update leaves sibling subvolumes alone, and the same layout on aarch64, are not yet tested.

## Context

Image-based systems often split the disk into several partitions: Fedora Silverblue separates boot from the rest, and systemd's image-based model (used by GNOME OS) keeps two OS partitions for A/B updates, each with a verification partition, beside the data partition. The owner asked whether we need several partitions like Silverblue or can have one.

## Options considered

- Several partitions, with sizes fixed at install time.
- The EFI system partition plus one btrfs partition holding everything else as subvolumes. Proposed by the orchestrator.

## Why

With one btrfs partition, free space is shared between the OS and the users' data, and no sizes have to be fixed at install time. The owner: "Ok that sounds good."

## Costs and accepted consequences

- Installing and booting with this layout is confirmed on x86_64. Updating with it, and aarch64, are not yet tested.
- Factory reset becomes deleting the users' and the machine's subvolumes rather than erasing a data partition. The state model's reset section is to be rewritten once the build test confirms the layout.

## Supersedes and superseded by

Nothing.

## Where the detail lives

- [04-state-model.md](../specs/04-state-model.md) section 1.3 (on disk) and section 10 (factory reset).

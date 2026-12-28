---
id: D428
title: The first installer erases one whole disk, works from one USB stick for every PC, and leads a person through protection at start-up
status: decided
date: 2026-12-26
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D463]
refines: [D106, D142, D511]
specs:
  - specs/21-boot-integrity.md
  - specs/28-hardware-profiles.md
---

# D428: The first installer

The first installer is a USB stick that needs no network. It erases one whole disk that the person chose, installs the system and restarts. The account is made after that.

- **Protection at start-up (Secure Boot)** is asked for, explained step by step, and may be left out after one more confirmation.
- **Installing beside another system** is not in the first version and comes soon after it, for the Mac above all.
- **One stick holds both versions of the system**, the standard one and the one for Nvidia cards, and picks the right one.
- **The smallest disk is 64 GB.** It may be raised to 128 GB before the first release if tests show 64 to be tight.

**Status:** decided on 2026-12-26 by the owner, answering task T1558 point by point.

## Context

Until now the system is installed by a command in a test image. An installer for people needed four answers that change what is built, and what a person has to know before they start.

## The four points

**Protection at start-up.** To have it, a person must usually clear keys in the computer's own settings first. Requiring it would shut out whoever cannot do that. The owner:

> "Yes. We're going to make sure to hold the user's hand for this. Even for advanced users it's super annoying to do."

**Another system on the computer.** The first version could erase one disk, or also make room beside Windows. The second is far more work and can go wrong in more ways. The owner accepted the first, with this:

> "Ok, but I think we'll quickly need to support partitioning. Especially on mac where people will pretty much need to install side by side."

**Computers with an Nvidia card.** There are two versions of the system for PCs ([D142](D142-base-and-nvidia-images.md)). Either one stick holds both, or people download the one they need. The owner:

> "We'll ship a tool to make the USB stick. That tool can download the correct version based on asking the user, or even through detection on the machine. As much as possible, let's try not to require downloading both images. Though if the nvidia image is a pure layer on top of the standard image, there might be a way to make it so that it doesn't take much more space. In which case let's do that instead."

It was measured the same day on the build of that day. The Nvidia version has 84 of its 94 pieces in common with the standard one. What it adds is 400 MB, about 165 MB of download beside the 1.1 GB of the standard version. So it is nearly a pure layer, and one stick holds both.

Measured again on 2026-12-27 (T1759), with the card's computing and video libraries in the image and the boot image counted: 84 of 95 pieces in common, about 0.72 GB more on the stick and 0.25 GB more to download. The decision stands.

**The smallest disk.** A disk under 64 GB leaves too little room for two versions of the system, the apps and a person's files. A smaller number can be allowed later, a larger one cannot be asked of computers that are already installed. The owner:

> "Yes. Even 128GB wouldn't be shocking at first until we get more requests."

## Costs and consequences accepted

- Somebody with one disk who wants to keep Windows cannot use the first version.
- The installer's command can install into two partitions that somebody made beforehand, and leaves the other system as it is (T1876). The screens do not offer it yet; they follow with T1619. No partition is made smaller by us.
- A computer installed without protection at start-up does not have the guarantee that only our system starts. The screens say so, then and later ([D106](D106-secure-boot-encouraged.md)).
- Everybody downloads about 250 MB (165 MB when this was decided) for a card that most do not have. In return nobody has to know which card they have.
- The tool that makes the stick ([D511](D511-bootable-usb-app.md)) is now part of how a person gets to the installer, and not only a way to try the system. It has to run on the computer a person has today. Until it exists, the stick is written with any common tool.
- If the two versions ever grow apart, the choice between one stick and two downloads is looked at again.

## Links

- Tasks T1558, T1559, T1561 (the installer), T1619 (beside another system), T745 (the tool)
- [D463](D463-installing-beside-windows.md): beside Windows
- [D426](D426-room-for-swap-is-set-aside-at-installation.md): the room for swap

---
id: D562
title: Prepare a PC installer on Windows, Linux and macOS
status: decided
date: 2026-12-28
decided_by: owner
supersedes: []
superseded_by: []
refined_by: []
refines: [D511]
specs:
  - specs/17-first-party-apps.md
---

# Prepare a PC installer on Windows, Linux and macOS

The first version of the bootable USB app will run on Windows, Linux and macOS. Each version prepares a drive that starts the installer on a PC.

**Decided on 28 December 2026 by the owner in T745 (Q546).**

## Context and alternatives

Someone can make the drive on the PC they intend to install on or use another computer. The choices were Windows alone, Windows with Linux, Windows with macOS, or all three.

## Why

The owner preferred all three systems for the first version.

## Consequences

Each system needs a working Kit app and a tested way to identify the removable drive, obtain permission, keep it unmounted and verify the result. T2182 records the gaps to check on actual hardware. The Windows build of Kit and raw readback on macOS still need to be demonstrated. Support for making a drive on a Mac leaves the installation target unchanged.

## Related decisions and specification

This refines [D511](D511-bootable-usb-app.md) and supersedes no decision. [D428](D428-the-first-installer.md) covers the PC installer. See [Bootable USB](../specs/17-first-party-apps.md#bootable-usb) for the proposed workflow.

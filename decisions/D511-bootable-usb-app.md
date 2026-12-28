---
id: D511
title: Make a bootable USB drive with a first-party Kit app
status: decided
date: 2026-12-23
decided_by: owner
supersedes: []
superseded_by: []
refined_by: [D428, D562]
refines: [D92]
specs:
  - specs/17-first-party-apps.md
---

# Make a bootable USB drive with a first-party Kit app

Ship a tool built with Kit that prepares a bootable USB drive. The tool can follow the first release.

**Decided on 2026-12-23 by the owner**, answering T607.

## Context

Someone trying the system needs a way to start it before installing it. T607 raised the experience of trying a system from its installer.

## Options and reason

The owner wants both a virtual machine on a Mac and a bootable USB drive as easy ways to try the system. The choice to ship our own Kit app was explicit. No comparison of third-party writers was part of the decision.

## Consequences

Apps owns the interface and OS supplies the image. T745 must establish how to identify the destination, warn about data loss and verify the result. [D562](D562-usb-writer-hosts.md) later settled the host systems. The operation that writes the image remains open.

This extends D92 and supersedes no decision. See the [first-party apps](../specs/17-first-party-apps.md) and the [Apps plan](../specs/apps-plan.md).
